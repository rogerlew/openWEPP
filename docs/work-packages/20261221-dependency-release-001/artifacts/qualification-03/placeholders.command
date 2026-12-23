bash -c git\ diff\ --unified=0\ \"\$1\"\ --\ crates\ tests\ \|\ rg\ \"\^\\+\[\^+\].\*\(todo\!\|unimplemented\!\)\"\;\ test\ \"\$\?\"\ -eq\ 1 bash 7e59ce7d4b24d8911acd7490fbdf3e148e129166 
