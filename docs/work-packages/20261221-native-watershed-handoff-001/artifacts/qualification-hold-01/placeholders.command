bash -c git\ diff\ --unified=0\ \"\$1\"\ --\ crates\ tests\ \|\ rg\ \"\^\\+\[\^+\].\*\(todo\!\|unimplemented\!\)\"\;\ test\ \"\$\?\"\ -eq\ 1 bash a2a4bea2b7953099ca5ee251a5d5237d70862a4e 
