"""Rerun the frozen v5 workflow into a NEW output directory.
Original source imports retain their immutable raw-input paths. Only output
locations are redirected. Unchanged source snapshots accompany the new outputs.
"""
import argparse,importlib.util,pathlib,shutil,subprocess,sys
SOURCE=pathlib.Path(__file__).resolve().parent

def load(name,path):
 spec=importlib.util.spec_from_file_location(name,path);module=importlib.util.module_from_spec(spec);sys.modules[name]=module;spec.loader.exec_module(module);return module

def main():
 parser=argparse.ArgumentParser();parser.add_argument('--out',type=pathlib.Path,required=True);args=parser.parse_args();out=args.out.resolve();out.mkdir(parents=True,exist_ok=False)
 for name in ('reconstruct_v5.py','validate_v5.py','epoch_folds_v1.py'):shutil.copyfile(SOURCE/name,out/name)
 reconstruction=load('review_reconstruction_v5',SOURCE/'reconstruct_v5.py');reconstruction.HERE=out;reconstruction.main()
 validation=load('review_validation_v5',SOURCE/'validate_v5.py');validation.P=out;validation.run()
 subprocess.run([sys.executable,str(out/'epoch_folds_v1.py')],check=True)
 print('Frozen v5 reconstruction, poison validation and epoch folds completed in',out)
if __name__=='__main__':main()
