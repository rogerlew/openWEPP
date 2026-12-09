"""Independent Decimal affine exponential and dense Radau/filter reconstruction.

No candidate code is imported. Exponentials use Taylor scaling/squaring; numerical
uncertainty is assessed by the runner at two independently rounded precisions.
"""
from decimal import Decimal as D, localcontext


def matrix(n):
    return [[D(0) for _ in range(n)] for _ in range(n)]


def identity(n):
    a = matrix(n)
    for i in range(n):
        a[i][i] = D(1)
    return a


def mul(a, b):
    cols = list(zip(*b))
    return [[sum((x*y for x, y in zip(row, col)), D(0)) for col in cols] for row in a]


def mv(a, v):
    return [sum((x*y for x, y in zip(row, v)), D(0)) for row in a]


def solve(a, b):
    a = [list(row) for row in a]
    b = list(b)
    n = len(b)
    for j in range(n):
        p = max(range(j, n), key=lambda i: abs(a[i][j]))
        if not a[p][j]:
            raise ArithmeticError('singular independent dense reference')
        a[j], a[p] = a[p], a[j]
        b[j], b[p] = b[p], b[j]
        for i in range(j+1, n):
            q = a[i][j]/a[j][j]
            for k in range(j+1, n):
                a[i][k] -= q*a[j][k]
            b[i] -= q*b[j]
    x = [D(0)]*n
    for i in reversed(range(n)):
        x[i] = (b[i]-sum((a[i][j]*x[j] for j in range(i+1, n)), D(0)))/a[i][i]
    return x


def expm(a, precision):
    n = len(a)
    norm = max(sum(abs(x) for x in row) for row in a)
    squarings = 0
    while norm > D('.5'):
        norm /= 2
        squarings += 1
    divisor = D(2)**squarings
    scaled = [[x/divisor for x in row] for row in a]
    total, term = identity(n), identity(n)
    for k in range(1, 2049):
        term = [[x/k for x in row] for row in mul(term, scaled)]
        total = [[x+y for x, y in zip(r, s)] for r, s in zip(total, term)]
        if max(abs(x) for row in term for x in row) < D(10)**(-precision-8):
            break
    else:
        raise ArithmeticError('exponential Taylor series did not converge')
    for _ in range(squarings):
        total = mul(total, total)
    return total


def reconstruct(case, precision=80):
    with localcontext() as ctx:
        ctx.prec = precision+16
        dec = lambda x: D(str(x))
        h = dec(case['h'])
        n = 5+len(case['a0'])
        j = matrix(n)
        for i, row in enumerate(case['a']):
            j[i][:5] = list(map(dec, row))
        for i, row in enumerate(case['k_receipts'], 5):
            j[i][:5] = list(map(dec, row))
        force = list(map(dec, case['b']+case['c_receipts']))
        start = list(map(dec, case['y0']+case['a0']))
        affine = matrix(n+1)
        for i in range(n):
            affine[i][:n] = [h*x for x in j[i]]
            affine[i][n] = h*force[i]
        exact = mv(expm(affine, precision), start+[D(1)])[:n]
        coeff = ((D(5)/12, -D(1)/12), (D(3)/4, D(1)/4))
        system = identity(2*n)
        rhs = []
        for s in range(2):
            rhs.extend(start[i]+h*sum(coeff[s])*force[i] for i in range(n))
            for t in range(2):
                for i in range(n):
                    for k in range(n):
                        system[s*n+i][t*n+k] -= h*coeff[s][t]*j[i][k]
        stages = solve(system, rhs)
        rates = [[x+y for x, y in zip(mv(j, state), force)]
                 for state in (start, stages[:n], stages[n:])]
        high = stages[n:]
        embedded = [start[i]+h*(rates[0][i]/4+3*rates[1][i]/8+3*rates[2][i]/8) for i in range(n)]
        defect = [x-y for x, y in zip(high, embedded)]
        filt = identity(n)
        for i in range(n):
            for k in range(n):
                filt[i][k] -= h*j[i][k]
        estimate = [8*x for x in solve(filt, solve(filt, defect))]
        return {'exact': exact, 'high': high, 'defect': defect, 'estimate': estimate}


def self_check():
    with localcontext() as ctx:
        ctx.prec = 100
        for x in ('0', '-1', '-100', '1'):
            actual = expm([[D(x)]], 80)[0][0]
            assert abs(actual-D(x).exp()) < D('1e-75')
        a = [[D(0), D(2)], [D(0), D(0)]]
        assert expm(a, 80) == [[D(1), D(2)], [D(0), D(1)]]
        assert solve([[D(4), D(1)], [D(2), D(3)]], [D(1), D(1)]) == [D('.2'), D('.2')]
    case = {'h':2, 'a':[[0]*5 for _ in range(5)], 'b':[1,0,0,0,0],
            'k_receipts':[[1,0,0,0,0]], 'c_receipts':[2],
            'y0':[.25,0,0,0,0], 'a0':[.1]}
    result = reconstruct(case)
    assert abs(result['exact'][0]-D('2.25')) < D('1e-75')
    assert abs(result['exact'][5]-D('6.6')) < D('1e-75')
    assert max(abs(x) for x in result['defect']) < D('1e-75')
    assert max(abs(x-y) for x,y in zip(result['high'],result['exact'])) < D('1e-75')
    print('PASS: independent exponential scalar/nilpotent, dense solve and affine/passive consistency self-checks')


if __name__ == '__main__':
    self_check()
