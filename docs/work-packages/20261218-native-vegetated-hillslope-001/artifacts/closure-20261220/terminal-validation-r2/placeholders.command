bash -c git\ diff\ --unified=0\ \"\$1\"\ --\ crates\ tests\ \|\ rg\ \"\^\\+\[\^+\].\*\(todo\!\|unimplemented\!\)\"\;\ test\ \"\$\?\"\ -eq\ 1 bash 823d7442ced6ee59328038b9a86593a600109a6f 
