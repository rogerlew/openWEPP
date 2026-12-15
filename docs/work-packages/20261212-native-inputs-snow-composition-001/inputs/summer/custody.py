"""Authenticate June 30 evidence before offline diagnostic use."""
import hashlib
from pathlib import Path

def verify():
    root=Path(__file__).resolve().parent
    raw=(root/'june30.sha256').read_bytes()
    if hashlib.sha256(raw).hexdigest()!='8b314178d6589abc1c6bfa5b70d969adf25821973daa9b9527a0ed1ca27c8bf6':
        raise ValueError('manifest')
    for line in raw.decode().splitlines():
        digest,name=line.split()
        if hashlib.sha256((root/name).read_bytes()).hexdigest()!=digest:
            raise ValueError(name)

if __name__=="__main__":
    verify()
    print("June 30 source manifest verified")
