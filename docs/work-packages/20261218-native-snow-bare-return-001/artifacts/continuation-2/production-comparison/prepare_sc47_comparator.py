from pathlib import Path
p=Path(__file__).resolve().parent;s=(p/'compare_v6.py').read_text()
start=s.index("   c.schema.append({'path':path,'reason':'Historical V4")
end=s.index(" for period,lo,hi",start)
s=s[:start]+s[end:]
start=s.index(' c.missing.extend(');end=s.index(' return c.finish()',start);s=s[:start]+s[end:]
s=s.replace('protocol-v6.md','sc47-protocol-v1.md')
(p/'compare_sc47_v1.py').write_text(s)
