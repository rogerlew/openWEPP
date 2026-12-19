bash -c git\ diff\ --unified=0\ \"\$1\"\ --\ crates\ tests\ \|\ rg\ \"\^\\+\[\^+\].\*\(todo\!\|unimplemented\!\)\"\;\ test\ \"\$\?\"\ -eq\ 1 bash 510eb850d44e3694bed57118e6d108fea2239f74 
