"""Passive discrete-ordinates reference for a finite, vacuum-backed slab.

This diagnostic implements the bounded plane-parallel reference described in
the work package.  It does not provide a runtime radiation owner.
"""

from __future__ import annotations

from dataclasses import dataclass
from functools import cached_property

import numpy as np
from scipy.linalg import LinAlgError, cholesky, eigh


class SlabDomainError(ValueError):
    """Raised before an unsupported discrete-ordinates system is solved."""


@dataclass(frozen=True)
class Slab:
    """A symmetric half-range quadrature and unweighted azimuth kernel.

    ``mu`` is strictly positive downward cosine and ``weights`` integrates one
    hemisphere.  ``kernel`` is ordered downward then upward and is normalized
    per unit cosine, before quadrature weights are applied.
    """

    mu: np.ndarray
    weights: np.ndarray
    kernel: np.ndarray
    omega: float

    def __post_init__(self) -> None:
        mu = np.asarray(self.mu, dtype=float)
        weights = np.asarray(self.weights, dtype=float)
        kernel = np.asarray(self.kernel, dtype=float)
        omega = float(self.omega)
        if mu.ndim != 1 or weights.ndim != 1 or mu.size == 0 or mu.shape != weights.shape:
            raise SlabDomainError("half-range quadrature shape")
        if not np.all(np.isfinite(mu)) or not np.all(np.isfinite(weights)):
            raise SlabDomainError("non-finite quadrature")
        if np.any(mu <= 0.0) or np.any(mu > 1.0) or np.any(weights <= 0.0):
            raise SlabDomainError("positive half-range quadrature required")
        if not np.isfinite(omega) or not 0.0 <= omega < 1.0:
            raise SlabDomainError("omega must be finite in [0, 1)")
        size = 2 * mu.size
        if kernel.shape != (size, size) or not np.all(np.isfinite(kernel)):
            raise SlabDomainError("kernel shape or finiteness")
        if np.any(kernel < 0.0):
            raise SlabDomainError("negative kernel coefficient")
        if np.max(np.abs(kernel - kernel.T)) > 1e-8:
            raise SlabDomainError("reciprocal kernel symmetry")
        reflection = np.r_[np.arange(mu.size, size), np.arange(mu.size)]
        if np.max(np.abs(kernel - kernel[np.ix_(reflection, reflection)])) > 1e-8:
            raise SlabDomainError("kernel reflection symmetry")
        full_weights = np.r_[weights, weights]
        if np.max(np.abs(kernel @ full_weights - 1.0)) > 1e-8:
            raise SlabDomainError("kernel phase normalization")
        object.__setattr__(self, "mu", mu.copy())
        object.__setattr__(self, "weights", weights.copy())
        object.__setattr__(self, "kernel", kernel.copy())
        object.__setattr__(self, "omega", omega)

    def _system(self) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
        count = self.mu.size
        full_weights = np.r_[self.weights, self.weights]
        signed_mu = np.r_[self.mu, -self.mu]
        root = np.sqrt(full_weights)
        hamiltonian = np.eye(2 * count) - self.omega * root[:, None] * self.kernel * root[None, :]
        try:
            cholesky(hamiltonian, lower=True, check_finite=True)
        except LinAlgError as error:
            raise SlabDomainError("non-passive transport operator") from error
        return signed_mu, root, hamiltonian, full_weights

    @cached_property
    def _modes(self) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray, float]:
        """Return the reflected decaying modal basis once for this slab."""
        signed_mu, root, hamiltonian, _weights = self._system()
        matrix_mu = np.diag(signed_mu)
        try:
            eigenvalue, eigenvector = eigh(matrix_mu, hamiltonian, driver="gvd", check_finite=True)
        except LinAlgError as error:
            raise SlabDomainError("generalized eigensolve failed") from error
        positive = eigenvalue > 0.0
        if np.count_nonzero(positive) != self.mu.size or np.any(~np.isfinite(eigenvalue)):
            raise SlabDomainError("unpaired modal spectrum")
        lam = eigenvalue[positive]
        if np.any(lam <= 0.0):
            raise SlabDomainError("non-decaying mode")
        positive_vector = eigenvector[:, positive]
        reflect = np.r_[np.arange(self.mu.size, 2 * self.mu.size), np.arange(self.mu.size)]
        negative_vector = positive_vector[reflect]
        pair_residual = float(np.max(np.abs(matrix_mu @ negative_vector + hamiltonian @ negative_vector * lam)))
        if pair_residual > 1e-8:
            raise SlabDomainError("modal reflection pairing")
        return signed_mu, root, lam, positive_vector, negative_vector, pair_residual

    def solve(self, tau: float) -> dict[str, float]:
        """Solve unit diffuse downward incidence above a vacuum lower face."""
        tau = float(tau)
        if not np.isfinite(tau) or tau < 0.0:
            raise SlabDomainError("tau must be finite and nonnegative")
        signed_mu, root, lam, positive_vector, negative_vector, pair_residual = self._modes
        if tau == 0.0:
            return {
                "R": 0.0, "R_face": 0.0, "A": 0.0, "T": 1.0, "T_face": 1.0,
                "loss": 0.0, "face_error": 0.0, "scaled_error": 0.0,
                "boundary_error": 0.0, "net_face_loss": 0.0,
                "absorption_integral": 0.0, "eigen_pair_error": pair_residual,
                "reflection_error": 0.0, "transmission_error": 0.0,
            }
        attenuation = np.exp(-tau / lam)
        down = positive_vector[: self.mu.size]
        up = positive_vector[self.mu.size :]
        source = np.sqrt(self.weights)
        block = np.block(
            [[down, up * attenuation], [up * attenuation, down]]
        )
        rhs = np.r_[source, np.zeros(self.mu.size)]
        try:
            coefficient = np.linalg.solve(block, rhs)
        except np.linalg.LinAlgError as error:
            raise SlabDomainError("vacuum boundary solve failed") from error
        x, y = coefficient[: self.mu.size], coefficient[self.mu.size :]
        top = positive_vector @ x + negative_vector @ (attenuation * y)
        bottom = positive_vector @ (attenuation * x) + negative_vector @ y
        flux_weight = 2.0 * self.mu * source
        incident = float(flux_weight @ source)
        reflected_face = float(flux_weight @ top[self.mu.size :])
        transmitted = float(flux_weight @ bottom[: self.mu.size])
        difference = -np.expm1(-tau / lam)
        modal_integral = positive_vector @ (lam * difference * x) + negative_vector @ (lam * difference * y)
        absorption = float(2.0 * (1.0 - self.omega) * (root @ modal_integral))
        downward_loss = float(flux_weight @ (down @ (difference * x) - up @ (difference * y)))
        # At tau=0 the two upward modal terms cancel.  This equivalent face
        # expression uses expm1 differences and avoids subtracting those terms.
        reflected = float(flux_weight @ (up @ (difference * x) - down @ (difference * y)))
        face_loss = incident - reflected_face - transmitted
        boundary_error = float(max(np.max(np.abs(top[: self.mu.size] - source)), np.max(np.abs(bottom[self.mu.size :]))))
        scaled_error = float(abs(downward_loss - reflected - absorption) / min(tau, 1.0))
        face_error = float(abs((reflected_face + absorption + transmitted) - incident))
        transmission_error = float(abs(transmitted - (incident - downward_loss)))
        if not all(0.0 <= value <= 1.0 for value in (reflected, reflected_face, absorption, transmitted)):
            raise SlabDomainError("non-passive face flux")
        if max(face_error, scaled_error, boundary_error, transmission_error) > 1e-8:
            raise SlabDomainError("face or integral closure")
        return {
            "R": reflected,
            "R_face": reflected_face,
            "A": absorption,
            "T": transmitted,
            "T_face": transmitted,
            "loss": downward_loss,
            "face_error": face_error,
            "scaled_error": scaled_error,
            "boundary_error": boundary_error,
            "net_face_loss": float(face_loss),
            "absorption_integral": absorption,
            "eigen_pair_error": pair_residual,
            "reflection_error": float(abs(reflected - reflected_face)),
            "transmission_error": transmission_error,
        }
