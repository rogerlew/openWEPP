"""Fresh parent replay of the advised p313 initial SOIL clamp; not Fortran execution."""
from pathlib import Path
import datetime, hashlib, json, math, struct, subprocess
ROOT = Path(__file__).resolve().parents[6]
FIXTURE = ROOT / 'tests/fixtures/disturbed_burn/forest_high_severity_loam/p313.man'
ORACLE = Path(__file__).resolve().parent.parent / 'frozen-startup-qa/p313-startup-oracle.json'
lines = FIXTURE.read_text().splitlines()
base = [float(x) for x in lines[34].split()]
residue = [float(x) for x in lines[37].split()]
assert base == [1.47, .4, 330., 1000., 0., .3]
assert residue[0] == 400.
source = json.loads(ORACLE.read_text())['default_tilage_grid_before_scon'][:2]
assert all(row['bd'] == 1460. and abs(row['clay']-.215)<1e-15 for row in source)
def f32(x): return struct.unpack('f',struct.pack('f',x))[0]
def calc(row, rounded):
    q = f32 if rounded else float
    bdcons, clay, bdtill = q(row['bd']), q(row['clay']), q(q(base[0])*q(1000.))
    age, rain = q(base[2]), q(q(residue[0])/q(1000.))
    raw = q(q(q(q(1650.)-q(q(2900.)*clay))+q(q(3000.)*q(clay*clay)))-q(q(.92)*bdtill))
    ao = max(raw,q(0.))
    bdirf = q(ao*q(rain/q(q(.01)+rain)))
    diff = q(bdcons-q(bdtill+ao))
    bdiwt = q(diff*q(q(1.)-q(math.exp(q(-q(.005)*age)))))
    before = q(q(bdtill+bdirf)+bdiwt)
    final = min(before,bdcons)
    assert before > bdcons and final == bdcons and not final < bdcons
    return dict(bdcons_kg_m3=bdcons, clay=clay, bdtill_kg_m3=bdtill, daycnt=age,
        rfcum_m=rain, raw_ao_kg_m3=raw, ao_kg_m3=ao, bdirf_kg_m3=bdirf,
        bddiff_kg_m3=diff, bdiwt_kg_m3=bdiwt, before_clamp_kg_m3=before,
        after_clamp_kg_m3=final, daily_consolidation_predicate=final<bdcons)
result = dict(evidence='Ran: fresh parent Python arithmetic replay; not original adviser payload, Fortran, model, or acceptance',
    utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
    baseline_commit=subprocess.check_output(['git','-C','/workdir/wepp-forest_260430_baseline','rev-parse','HEAD'],text=True).strip(),
    fixture=str(FIXTURE),fixture_sha256=hashlib.sha256(FIXTURE.read_bytes()).hexdigest(),
    normalized_operand_source=str(ORACLE), normalized_operand_sha256=hashlib.sha256(ORACLE.read_bytes()).hexdigest(),
    source_limit='Uses only independently reconstructed top-two bd/clay; v1 mixed conductivity and cumulative-coordinate discrepancies are unrelated and not reused.',
    baseline_citations=['infile.for:768-778,1357-1359,1429-1434','scon.for:182-195','soil.for:699-734','soil.for:464-584'],
    binary64=[calc(row,False) for row in source], rounded_binary32=[calc(row,True) for row in source],
    limitations=['No full binary32 INPUT/TILAGE execution','Zero surface-sequence and daily induction remain separately cited static adviser evidence; this script does not certify their runtime custody','Erosion consolidation carry rfcum=0 is not baseline initial rfcum=.4'])
print(json.dumps(result,indent=2))
