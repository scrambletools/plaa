# Distribution

plaa must follow the Scramble Tools operations policy for distribution.
It targets:

| System | Processors | Where |
|---|---|---|
| Windows | x86-64, ARM64 | [plaa.run](https://plaa.run) |
| Windows | x86-64, ARM64 | winget |
| Windows | x86-64, ARM64 | Microsoft Store |
| macOS | Apple Silicon, Intel | [plaa.run](https://plaa.run) |
| macOS | Apple Silicon, Intel | Homebrew |
| macOS | Apple Silicon, Intel | Mac App Store |
| iPhone, iPad | ARM64 | App Store |
| Android: phones, tablets, desktop | x86-64, ARM64 | [plaa.run](https://plaa.run) |
| Android: phones, tablets, desktop | x86-64, ARM64 | Google Play |
| Linux: Debian, Ubuntu | x86-64, ARM64, RISC-V | [plaa.run](https://plaa.run) |
| Linux: Fedora | x86-64, ARM64, RISC-V | [plaa.run](https://plaa.run) |
| Linux: Arch | x86-64, ARM64, RISC-V | [plaa.run](https://plaa.run) |
| Linux: Omarchy | x86-64, ARM64 | Omarchy Package Repository |

plaa.run's downloads come from this repository's releases. Every other
build, test builds included, goes out through the shared process in
`scrambletools/publishing`, as [docs/RELEASING.md](docs/RELEASING.md#stores)
says.
