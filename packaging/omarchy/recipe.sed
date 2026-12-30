/^arch=/s/ 'riscv64'//
s/ 'avb-endpointd[^']*'//
/^install=/d
s/^optdepends=(/&'avb-endpointd: AVB speakers and amplifiers, with gptpd, both from plaa.run'\
            /
