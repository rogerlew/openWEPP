//! One block-banded LU core for the two admitted layouts; no dense fallback.
use crate::*;

pub const ORDER: [(usize, usize); 10] = [
    (0, 0),
    (0, 1),
    (1, 0),
    (1, 1),
    (0, 2),
    (1, 2),
    (0, 3),
    (1, 3),
    (0, 4),
    (1, 4),
];
const A: [[f64; 2]; 2] = [[5.0 / 12.0, -1.0 / 12.0], [0.75, 0.25]];

/// Factored canonical block-banded matrix.  EXP-005 retains this object only
/// while its explicit matrix identity remains unchanged.
pub struct Factor<const N: usize> {
    lu: [[f64; N]; N],
    permutation: [usize; N],
    starts: [usize; 5],
    owner: [usize; N],
}

impl<const N: usize> Factor<N> {
    // Explicit matrix coordinates preserve the Schur block bounds.
    #[allow(clippy::needless_range_loop)]
    #[inline(always)]
    pub fn new(mut lu: [[f64; N]; N]) -> Result<Self, RadauProofError> {
        let sizes = match N {
            5 => [2, 1, 1, 1],
            10 => [4, 2, 2, 2],
            _ => {
                return Err(RadauProofError::InvalidInput {
                    field: "block_layout",
                })
            }
        };
        let mut starts = [0; 5];
        let mut owner = [0; N];
        for block in 0..4 {
            starts[block + 1] = starts[block] + sizes[block];
            owner[starts[block]..starts[block + 1]].fill(block);
        }
        for r in 0..N {
            for c in 0..N {
                if !lu[r][c].is_finite() {
                    return Err(RadauProofError::NonFiniteResidual {
                        stage: 0,
                        operand: "factor_input",
                    });
                }
                if owner[r].abs_diff(owner[c]) > 1 && lu[r][c] != 0.0 {
                    return Err(RadauProofError::InvalidInput {
                        field: "block_bandwidth",
                    });
                }
            }
        }
        let mut permutation = std::array::from_fn(|i| i);
        for block in 0..4 {
            let lo = starts[block];
            let end = starts[block + 1];
            let next_end = starts[(block + 2).min(4)];
            // Freeze scales after the previous block's Schur update, before
            // this block's first local elimination; carry them through swaps.
            let mut scales = [0.0_f64; N];
            for r in lo..end {
                scales[r] = lu[r][lo..end].iter().fold(0.0_f64, |s, x| s.max(x.abs()));
                if scales[r] == 0.0 || !scales[r].is_finite() {
                    return Err(RadauProofError::BlockPivotFailure {
                        block: block as u8,
                        pivot: (r - lo) as u8,
                    });
                }
            }
            for k in lo..end {
                let mut pivot = k;
                for r in k + 1..end {
                    if lu[r][k].abs() / scales[r] > lu[pivot][k].abs() / scales[pivot] {
                        pivot = r;
                    }
                }
                if !lu[pivot][k].is_finite()
                    || lu[pivot][k].abs() <= 64.0 * f64::EPSILON * scales[pivot]
                {
                    return Err(RadauProofError::BlockPivotFailure {
                        block: block as u8,
                        pivot: (k - lo) as u8,
                    });
                }
                lu.swap(k, pivot);
                permutation.swap(k, pivot);
                scales.swap(k, pivot);
                // Only current/next blocks participate. Lower factors survive
                // row swaps so P*A=L*U remains valid for subsequent RHS solves.
                for r in k + 1..next_end {
                    let q = lu[r][k] / lu[k][k];
                    if !q.is_finite() {
                        return Err(RadauProofError::BlockSolveFailure { block: block as u8 });
                    }
                    lu[r][k] = q;
                    for c in k + 1..next_end {
                        lu[r][c] -= q * lu[k][c];
                        if !lu[r][c].is_finite() {
                            return Err(RadauProofError::BlockSolveFailure { block: block as u8 });
                        }
                    }
                }
            }
        }
        Ok(Self {
            lu,
            permutation,
            starts,
            owner,
        })
    }

    #[inline(always)]
    pub fn solve(&self, rhs: [f64; N]) -> Result<[f64; N], RadauProofError> {
        if rhs.iter().any(|x| !x.is_finite()) {
            return Err(RadauProofError::NonFiniteResidual {
                stage: 0,
                operand: "factor_rhs",
            });
        }
        let mut x = std::array::from_fn(|i| rhs[self.permutation[i]]);
        for r in 0..N {
            let lo = self.starts[self.owner[r].saturating_sub(1)];
            for c in lo..r {
                x[r] -= self.lu[r][c] * x[c];
            }
            if !x[r].is_finite() {
                return Err(RadauProofError::BlockSolveFailure {
                    block: self.owner[r] as u8,
                });
            }
        }
        for r in (0..N).rev() {
            let end = self.starts[(self.owner[r] + 2).min(4)];
            for c in r + 1..end {
                x[r] -= self.lu[r][c] * x[c];
            }
            x[r] /= self.lu[r][r];
            if !x[r].is_finite() {
                return Err(RadauProofError::BlockSolveFailure {
                    block: self.owner[r] as u8,
                });
            }
        }
        Ok(x)
    }
}

impl BlockBanded {
    pub fn factor_solve<const N: usize>(
        a: [[f64; N]; N],
        b: [f64; N],
    ) -> Result<FactorOutput<N>, RadauProofError> {
        Ok(FactorOutput {
            x: Factor::new(a)?.solve(b)?,
        })
    }
}
impl BlockBandedRadau10 {
    pub fn factor(a: [[f64; 10]; 10]) -> Result<Factor<10>, RadauProofError> {
        Factor::new(a)
    }
    pub fn factor_solve(
        a: [[f64; 10]; 10],
        b: [f64; 10],
    ) -> Result<FactorOutput<10>, RadauProofError> {
        BlockBanded::factor_solve(a, b)
    }
}

fn support(h: f64) -> Result<(), RadauProofError> {
    if !h.is_finite() || h <= 0.0 {
        return Err(RadauProofError::InvalidInput { field: "support_h" });
    }
    Ok(())
}
fn finite(value: f64, stage: usize, operand: &'static str) -> Result<f64, RadauProofError> {
    if !value.is_finite() {
        return Err(RadauProofError::NonFiniteResidual {
            stage: stage as u8,
            operand,
        });
    }
    Ok(value)
}
impl RadauResidual {
    #[inline(always)]
    pub fn evaluate(
        y0: [f64; 5],
        h: f64,
        first: &StageOutput,
        second: &StageOutput,
    ) -> Result<ResidualOutput, RadauProofError> {
        support(h)?;
        for x in y0 {
            finite(x, 0, "start")?;
        }
        let stages = [first, second];
        for (s, stage) in stages.iter().enumerate() {
            for x in stage
                .y
                .iter()
                .chain(&stage.f_y)
                .chain(stage.dy_dz.iter().flatten())
                .chain(stage.jacobian_by_z.iter().flatten())
            {
                finite(*x, s, "stage_operand")?;
            }
        }
        let mut value = [0.0; 10];
        let mut jacobian = [[0.0; 10]; 10];
        for (r, &(s, i)) in ORDER.iter().enumerate() {
            value[r] = finite(
                stages[s].y[i] - y0[i] - h * (A[s][0] * first.f_y[i] + A[s][1] * second.f_y[i]),
                s,
                "residual",
            )?;
            for (c, &(t, j)) in ORDER.iter().enumerate() {
                let caloric = if s == t { stages[s].dy_dz[i][j] } else { 0.0 };
                jacobian[r][c] = finite(
                    caloric - h * A[s][t] * stages[t].jacobian_by_z[i][j],
                    s,
                    "residual_jacobian",
                )?;
            }
        }
        Ok(ResidualOutput { value, jacobian })
    }
}

fn filter_error(error: RadauProofError) -> RadauProofError {
    match error {
        RadauProofError::BlockPivotFailure { block, pivot } => {
            RadauProofError::FilterPivotFailure { block, pivot }
        }
        RadauProofError::BlockSolveFailure { .. } => RadauProofError::NonFiniteEstimator {
            operand: "filter_solve",
        },
        RadauProofError::NonFiniteResidual { operand, .. } => {
            RadauProofError::NonFiniteEstimator { operand }
        }
        other => other,
    }
}
impl AugmentedDoubleFilter {
    pub fn apply(
        h: f64,
        j: [[f64; 5]; 5],
        k: &[[f64; 5]],
        d: [f64; 5],
        da: &[f64],
    ) -> Result<FilterOutput, RadauProofError> {
        let mut filtered_receipts = vec![0.; da.len()];
        let filtered_y = Self::apply_into(h, j, k, d, da, &mut filtered_receipts)?;
        Ok(FilterOutput {
            filtered_y,
            filtered_receipts,
        })
    }
    pub fn apply_fixed(
        h: f64,
        j: [[f64; 5]; 5],
        k: &[[f64; 5]; 22],
        d: [f64; 5],
        da: &[f64; 22],
    ) -> Result<([f64; 5], [f64; 22]), RadauProofError> {
        let mut output = [0.; 22];
        let y = Self::apply_into(h, j, k, d, da, &mut output)?;
        Ok((y, output))
    }
    fn apply_into(
        h: f64,
        j: [[f64; 5]; 5],
        k: &[[f64; 5]],
        d: [f64; 5],
        da: &[f64],
        output: &mut [f64],
    ) -> Result<[f64; 5], RadauProofError> {
        support(h)?;
        if k.len() != da.len() || output.len() != da.len() {
            return Err(RadauProofError::InvalidInput {
                field: "passive_dimensions",
            });
        }
        if j.iter()
            .flatten()
            .chain(k.iter().flatten())
            .chain(&d)
            .chain(da)
            .any(|x| !x.is_finite())
        {
            return Err(RadauProofError::NonFiniteEstimator {
                operand: "filter_input",
            });
        }
        let f = std::array::from_fn(|r| {
            std::array::from_fn(|c| (if r == c { 1.0 } else { 0.0 }) - h * j[r][c])
        });
        let factor = Factor::new(f).map_err(filter_error)?;
        let x = factor.solve(d).map_err(filter_error)?;
        let v = factor.solve(x).map_err(filter_error)?;
        let filtered_y = v.map(|x| 8.0 * x);
        for ((row, d), result) in k.iter().zip(da).zip(output.iter_mut()) {
            let u = d + h * row.iter().zip(x).map(|(a, b)| a * b).sum::<f64>();
            *result = 8.0 * (u + h * row.iter().zip(v).map(|(a, b)| a * b).sum::<f64>());
        }
        if filtered_y
            .iter()
            .chain(output.iter())
            .any(|x| !x.is_finite())
        {
            return Err(RadauProofError::NonFiniteEstimator {
                operand: "filter_output",
            });
        }
        Ok(filtered_y)
    }
}

pub fn linear_eval(input: LinearInput) -> Result<LinearOutput, RadauProofError> {
    support(input.h)?;
    if input.k_receipts.len() != input.c_receipts.len() || input.k_receipts.len() != input.a0.len()
    {
        return Err(RadauProofError::InvalidInput {
            field: "passive_dimensions",
        });
    }
    for x in input
        .a
        .iter()
        .flatten()
        .chain(&input.b)
        .chain(&input.y0)
        .chain(input.k_receipts.iter().flatten())
        .chain(&input.c_receipts)
        .chain(&input.a0)
    {
        finite(*x, 0, "linear_input")?;
    }
    let mut matrix = [[0.0; 10]; 10];
    let mut rhs = [0.0; 10];
    for (r, &(s, i)) in ORDER.iter().enumerate() {
        rhs[r] = finite(
            input.y0[i] + input.h * (A[s][0] + A[s][1]) * input.b[i],
            s,
            "linear_rhs",
        )?;
        for (c, &(t, j)) in ORDER.iter().enumerate() {
            matrix[r][c] = (if r == c { 1.0 } else { 0.0 }) - input.h * A[s][t] * input.a[i][j];
        }
    }
    let solution = BlockBandedRadau10::factor_solve(matrix, rhs)?.x;
    let mut states = [[0.0; 5]; 2];
    for (r, &(s, i)) in ORDER.iter().enumerate() {
        states[s][i] = solution[r];
    }
    let rates = |y: [f64; 5]| -> [f64; 5] {
        std::array::from_fn(|i| {
            input.b[i] + input.a[i].iter().zip(y).map(|(a, b)| a * b).sum::<f64>()
        })
    };
    let f0 = rates(input.y0);
    let f1 = rates(states[0]);
    let f2 = rates(states[1]);
    let high_y = std::array::from_fn(|i| input.y0[i] + input.h * (0.75 * f1[i] + 0.25 * f2[i]));
    let raw_defect_y = std::array::from_fn(|i| {
        high_y[i] - (input.y0[i] + input.h * (0.25 * f0[i] + 0.375 * f1[i] + 0.375 * f2[i]))
    });
    let mut passive_receipts = Vec::with_capacity(input.a0.len());
    let mut raw_defect_receipts = Vec::with_capacity(input.a0.len());
    for p in 0..input.a0.len() {
        let rate = |y: [f64; 5]| {
            input.c_receipts[p]
                + input.k_receipts[p]
                    .iter()
                    .zip(y)
                    .map(|(a, b)| a * b)
                    .sum::<f64>()
        };
        let q0 = rate(input.y0);
        let q1 = rate(states[0]);
        let q2 = rate(states[1]);
        let high = input.a0[p] + input.h * (0.75 * q1 + 0.25 * q2);
        let low = input.a0[p] + input.h * (0.25 * q0 + 0.375 * q1 + 0.375 * q2);
        passive_receipts.push(high);
        raw_defect_receipts.push(high - low);
    }
    for x in high_y.iter().chain(&passive_receipts) {
        finite(*x, 0, "linear_high")?;
    }
    let estimate = AugmentedDoubleFilter::apply(
        input.h,
        input.a,
        &input.k_receipts,
        raw_defect_y,
        &raw_defect_receipts,
    )?;
    Ok(LinearOutput {
        high_y,
        passive_receipts,
        raw_defect_y,
        raw_defect_receipts,
        estimated_error_y: estimate.filtered_y,
        estimated_error_receipts: estimate.filtered_receipts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(clippy::needless_range_loop)] // Independent reference Gaussian elimination.
    fn dense(mut a: [[f64; 10]; 10], mut b: [f64; 10]) -> [f64; 10] {
        for k in 0..10 {
            let p = (k..10)
                .max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))
                .unwrap();
            a.swap(k, p);
            b.swap(k, p);
            for r in k + 1..10 {
                let q = a[r][k] / a[k][k];
                for c in k..10 {
                    a[r][c] -= q * a[k][c];
                }
                b[r] -= q * b[k];
            }
        }
        let mut x = [0.; 10];
        for r in (0..10).rev() {
            x[r] = (b[r] - (r + 1..10).map(|c| a[r][c] * x[c]).sum::<f64>()) / a[r][r];
        }
        x
    }
    #[test]
    fn forced_local_swaps_preserve_prior_lower_factors_for_two_rhs() {
        let mut a = [[0.; 10]; 10];
        for (i, row) in a.iter_mut().enumerate() {
            row[i] = 5.;
        }
        for offset in [0, 4] {
            a[offset][offset] = 0.;
            a[offset][offset + 1] = 3.;
            a[offset + 1][offset] = 2.;
            a[offset + 1][offset + 1] = 4.;
        }
        a[4][2] = 0.3;
        a[5][3] = 0.7;
        a[2][4] = 0.2;
        a[3][5] = 0.6;
        a[6][4] = 0.2;
        a[4][6] = 0.4;
        let factor = Factor::new(a).unwrap();
        assert_ne!(factor.permutation[0], 0);
        assert_ne!(factor.permutation[4], 4);
        for rhs in [
            std::array::from_fn(|i| (i + 1) as f64),
            std::array::from_fn(|i| (10 - i) as f64),
        ] {
            let expected = dense(a, rhs);
            let actual = factor.solve(rhs).unwrap();
            for (x, y) in actual.into_iter().zip(expected) {
                assert!((x - y).abs() < 1e-11, "{x} != {y}");
            }
        }
    }
}
