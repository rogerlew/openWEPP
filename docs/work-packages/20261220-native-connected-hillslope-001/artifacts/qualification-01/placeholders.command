bash -c git\ diff\ --unified=0\ \"\$1\"\ --\ crates\ tests\ \|\ rg\ \"\^\\+\[\^+\].\*\(todo\!\|unimplemented\!\)\"\;\ test\ \"\$\?\"\ -eq\ 1 bash bb88f816e0547616330b2ec268adba570b897d88 
