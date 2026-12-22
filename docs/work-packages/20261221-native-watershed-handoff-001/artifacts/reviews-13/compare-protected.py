from pathlib import Path
import hashlib,json,sys,datetime
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def read(path):
    return json.loads(path.read_text())
prev=Path("docs/work-packages/20261220-native-connected-hillslope-001/artifacts")
baseline=read(prev/'fresh-versus-qualified.json')
assert baseline['status']=='PASS' and len(baseline['daily_file_comparisons'])==20
original=prev/'fresh-reproduction-01'
reports=[]
paths=set()
for row in baseline['daily_file_comparisons']:
    path=row['path']
    assert path not in paths and sha(original/path)==row['sha256']
    paths.add(path)
for name in sys.argv[1:]:
    root=Path(name)
    build=read(root/'build-record.json')
    assert read(root/'execution-verified.json')['inputs_verified']==31
    protected=root/'protected'
    data=read(protected/'reconstruction.json')
    assert read(protected/'identity.before.json')==read(protected/'identity.after.json')
    for row in baseline['daily_file_comparisons']:
        assert sha(protected/row['path'])==row['sha256'],row['path']
    for key in ['whole_run','lower_response']:
        assert data[key]==read(original/'reconstruction.json')[key],key
    for key in ['source_files','additional_source_files','workflow_files','driver_sha256']:
        assert build[key]==read(Path(sys.argv[1])/'build-record.json')[key], key
    reports.append(dict(path=str(root),build_commit=build['source_commit'],build_record_sha256=sha(root/'build-record.json'),
                        source_counts={k:len(build[k]) for k in ['source_files','additional_source_files','workflow_files']},
                        protected_whole_run_equal=True,protected_lower_response_equal=True))
print(json.dumps(dict(utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),status='PASS',
    protected_files=baseline['daily_file_comparisons'],prior_comparison_sha256=sha(prev/'fresh-versus-qualified.json'),
    all_build_input_maps_equal=len(reports)>1,builds=reports),indent=2))
