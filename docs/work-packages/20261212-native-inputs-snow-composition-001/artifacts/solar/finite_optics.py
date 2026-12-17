"""Fail-closed finite-layer NIR reference; it is not production radiation code."""
from dataclasses import dataclass
from pathlib import Path
import hashlib
import math

import miepython
import mpmath as mp

RHO_ICE = 917.0
RHO_WATER = 1000.0
WAVELENGTH_MIN_M = 0.9e-6
WAVELENGTH_MAX_M = 1.7e-6


class OpticalDomainError(ValueError):
    pass


@dataclass(frozen=True)
class OpticalProperties:
    tau: float
    omega: float
    g: float
    fraction: float
    wavelength_m: float | None = None


@dataclass(frozen=True)
class TransportResult:
    top_net: object
    bottom_net: object
    bottom_down: object
    absorbed: object
    absorbed_integral: object
    floor_up: object
    layers: tuple = ()


HERE = Path(__file__).resolve().parent
ICE_TABLE = HERE.parents[2] / "20261210-native-ground-default-adoption-001/inputs/data-review/warren-brandt-2008-ice-optics.dat"
WATER_TABLE = HERE.parents[1] / "inputs/solar/Rowe-273K.yml"
ICE_TABLE_SHA256 = "891d0e0690cc6c6ed2dfe81291fa20a3af177fa85ef93127c58c5f86d3c370af"
WATER_TABLE_SHA256 = "c4bb53b5af850ae0488701087ff876701cec221e275a368db9d76051e06eb13f"


def _linear(table, wavelength_um):
    if hashlib.sha256(table.read_bytes()).hexdigest() != ICE_TABLE_SHA256:
        raise OpticalDomainError("Warren--Brandt table SHA-256 does not match pinned input")
    values = []
    for line in table.read_text().splitlines():
        fields = line.split()
        if len(fields) == 3 and not line.startswith("#"):
            try:
                values.append(tuple(map(float, fields)))
            except ValueError:
                pass
    if not values or wavelength_um < values[0][0] or wavelength_um > values[-1][0]:
        raise OpticalDomainError("wavelength is outside retained table support")
    for lo, hi in zip(values, values[1:]):
        if lo[0] <= wavelength_um <= hi[0]:
            t = (wavelength_um - lo[0]) / (hi[0] - lo[0])
            return lo[1] + t * (hi[1] - lo[1]), lo[2] + t * (hi[2] - lo[2])
    return values[-1][1], values[-1][2]


def _water_index(wavelength_um):
    if hashlib.sha256(WATER_TABLE.read_bytes()).hexdigest() != WATER_TABLE_SHA256:
        raise OpticalDomainError("Rowe table SHA-256 does not match pinned input")
    values = []
    active = False
    for line in WATER_TABLE.read_text().splitlines():
        if "data: |" in line:
            active = True
            continue
        if active:
            fields = line.split()
            if len(fields) == 3:
                values.append(tuple(map(float, fields)))
    if not values or wavelength_um < values[0][0] or wavelength_um > values[-1][0]:
        raise OpticalDomainError("wavelength is outside retained water table support")
    for lo, hi in zip(values, values[1:]):
        if lo[0] <= wavelength_um <= hi[0]:
            t = (wavelength_um - lo[0]) / (hi[0] - lo[0])
            return lo[1] + t * (hi[1] - lo[1]), lo[2] + t * (hi[2] - lo[2])
    return values[-1][1], values[-1][2]


def optical_properties(wavelength_m, radius_m, ice_mass_kg_m2, water_mass_kg_m2, fraction, temperature_k):
    """Equal-radius ice/water sphere mixture prescribed by the package."""
    if not all(math.isfinite(v) for v in (wavelength_m, radius_m, ice_mass_kg_m2, water_mass_kg_m2, fraction, temperature_k)):
        raise OpticalDomainError("all operands must be finite")
    if not WAVELENGTH_MIN_M <= wavelength_m <= WAVELENGTH_MAX_M:
        raise OpticalDomainError("NIR wavelength must be in [0.9, 1.7] um")
    if not 30e-6 <= radius_m <= 1500e-6 or ice_mass_kg_m2 <= 0 or water_mass_kg_m2 < 0 or not 0 < fraction <= 1:
        raise OpticalDomainError("invalid radius, condensed mass, or cover fraction")
    if not 0 < temperature_k <= 273.15 or (water_mass_kg_m2 > 0 and temperature_k != 273.15):
        raise OpticalDomainError("coexisting ice and liquid require 273.15 K")
    volume = ice_mass_kg_m2 / RHO_ICE + water_mass_kg_m2 / RHO_WATER
    if not math.isfinite(volume) or volume<=0:
        raise OpticalDomainError("volume")
    liquid_volume_fraction = (water_mass_kg_m2 / RHO_WATER) / volume
    if liquid_volume_fraction > 0.25:
        raise OpticalDomainError("liquid volume fraction exceeds 0.25")
    wave_um = wavelength_m * 1e6
    ni, ki = _linear(ICE_TABLE, wave_um)
    nw, kw = _water_index(wave_um)
    # miepython follows the optics convention m=n-i*k for absorbing media.
    qi_ext, qi_sca, _, gi = miepython.efficiencies(complex(ni, -ki), 2 * radius_m, wavelength_m)
    qw_ext, qw_sca, _, gw = miepython.efficiencies(complex(nw, -kw), 2 * radius_m, wavelength_m)
    v = liquid_volume_fraction
    qext = (1 - v) * qi_ext + v * qw_ext
    qsca = (1 - v) * qi_sca + v * qw_sca
    if not (math.isfinite(qext) and math.isfinite(qsca) and qext > 0 and 0 <= qsca <= qext):
        raise OpticalDomainError("Mie mixture is outside physical efficiency domain")
    # The package calls for volume mixing of the two phase asymmetries.
    g = (1 - v) * gi + v * gw
    if not math.isfinite(g) or not -1 < g <= 1:
        raise OpticalDomainError("Mie mixture has invalid asymmetry")
    cross_section = 4 * radius_m * fraction
    if cross_section<=0:
        raise OpticalDomainError("area")
    tau = 3 * volume * qext / cross_section
    if not math.isfinite(tau) or tau<=0:
        raise OpticalDomainError("optical depth")
    return OpticalProperties(tau, qsca / qext, g, fraction, wavelength_m)


def propagate(layers, mu, albedo, direct_top, diffuse_top):
    """70-decimal matrix-exponential quadrature reference with one Lambertian floor."""
    if not all(math.isfinite(v) for v in (mu, albedo, direct_top, diffuse_top)) or not (0 < mu <= 1 and 0 <= albedo <= 1) or direct_top < 0 or diffuse_top < 0:
        raise OpticalDomainError("invalid beam, floor, or incident flux")
    layers = tuple(layers)
    if not layers:
        with mp.workdps(70):
            down = mp.mpf(direct_top) + mp.mpf(diffuse_top)
            up = mp.mpf(albedo)*down
            net = down-up
            return TransportResult(net, net, down, mp.mpf("0"), mp.mpf("0"), up)
    if any(x.wavelength_m!=layers[0].wavelength_m for x in layers):
        raise OpticalDomainError("mixed wavelength stack")
    f = layers[0].fraction
    if not all(all(math.isfinite(v) for v in (x.fraction, x.tau, x.omega, x.g)) and 0 < x.fraction <= 1 and x.fraction == f and x.tau >= 0 and 0 <= x.omega <= 1 and 0 <= x.g < 1 for x in layers):
        raise OpticalDomainError("layers require one valid common covered fraction")
    with mp.workdps(70):
        mu, alpha, B0, D0, f = map(mp.mpf, (mu, albedo, direct_top, diffuse_top, f))
        matrices = []
        for layer in layers:
            tau, w, g = map(mp.mpf, (layer.tau, layer.omega, layer.g))
            a = 1 - w * g * g
            if a <= 0:
                raise OpticalDomainError("delta scaling denominator is nonpositive")
            x, o, b = a * tau, w * (1 - g * g) / a, g / (1 + g)
            p = mp.sqrt(3) * (2 - o * (1 + b)) / 2
            q = mp.sqrt(3) * o * (1 - b) / 2
            c = (1 - mp.sqrt(3) * b * mu) / 2
            M = mp.matrix([[-p, q, o * (1-c) / mu], [-q, p, -o*c / mu], [0, 0, -1 / mu]])
            matrices.append((x, o, mp.expm(M*x), M))
        transfer = mp.eye(3)
        for _, _, T, _ in matrices:
            transfer = T * transfer
        denominator = transfer[1, 1] - alpha * (transfer[2, 1] + transfer[0, 1])
        if denominator == 0:
            raise OpticalDomainError("Lambertian-floor boundary is singular")
        u0 = (alpha * ((transfer[2, 0]+transfer[0, 0])*D0 + (transfer[2, 2]+transfer[0, 2])*B0) - transfer[1, 0]*D0 - transfer[1, 2]*B0) / denominator
        state = mp.matrix([D0, u0, B0])
        layer_fluxes = []
        for x, o, T, M in matrices:
            start = state
            def density(z):
                y = mp.expm(M*z) * start
                return mp.sqrt(3)*(1-o)*(y[0]+y[1]) + (1-o)*y[2]/mu
            integral = f*mp.quad(density,[0,x])
            state = T * state
            power = f*((start[0]+start[2]-start[1])-(state[0]+state[2]-state[1]))
            if not all(mp.isfinite(v) for v in (*state,power,integral)) or abs(power-integral)>mp.mpf("1e-40"):
                raise OpticalDomainError("layer closure")
            layer_fluxes.append((power,integral))
        if abs(state[1]-alpha*(state[2]+state[0]))>mp.mpf("1e-40"):
            raise OpticalDomainError("floor closure")
        covered_top = B0 + D0 - u0
        covered_bottom = state[2] + state[0] - state[1]
        bare_net = (1-alpha) * (B0 + D0)
        top_net = f*covered_top + (1-f)*bare_net
        bottom_net = f*covered_bottom + (1-f)*bare_net
        bottom_down = f*(state[2]+state[0]) + (1-f)*(B0+D0)
        floor_up = f*state[1] + (1-f)*alpha*(B0+D0)
        return TransportResult(top_net, bottom_net, bottom_down, top_net-bottom_net, mp.fsum(v for _,v in layer_fluxes), floor_up, tuple(layer_fluxes))
