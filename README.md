# Oki 66k Bit-Perfect Transpiler

An architecture-aware transpiler and lifter for the **Oki 66k (nX-8/200)** series of microcontrollers, specifically optimized for **Honda ECU (OBD1/OBD2)** reverse engineering.

## Features

- **Bit-Perfect Round-Trip**: Guarantees 100% functional parity when converting between Assembly and C.
- **C-Lifting**: Translates raw 66k assembly into readable C logic, including:
    - Register mapping (ACC, X1, X2, DP, etc.)
    - Bit manipulation (e.g., `bit_set(TCON0.2)`)
    - Control flow recovery (Conditional jumps, JRNZ)
- **Architecture-Aware**: Understands Oki-specific features like Special Function Registers (SFRs), Register Banking, and Vectored Calls (VCAL).
- **Audit Trail**: Preserves memory addresses and original machine code in C comments for verifiable reverse engineering.

## Quick Start

### 1. Lift Assembly to C
Convert a disassembly (from `dasm662`) into an editable C file:
```bash
./oki66k-transpiler firmware.asm > firmware.c
```

### 2. Compile C back to Assembly
After editing your C logic, convert it back to Oki 66k compatible assembly:
```bash
./oki66k-transpiler firmware.c > firmware_new.asm
```

### 3. Generate Binary
Use `asm662` to assemble the output back into a production-ready binary:
```bash
asm662 firmware_new.asm firmware_new.bin
```

## Supported Architectures
- Oki MSM66201
- Oki MSM66207 (Honda OBD1/OBD2)
- Oki MSM66301

## Why this exists
The Oki 66k family uses unique hardware states (like the DD flag) that make generic transpilers produce incorrect logic. This tool was built to bridge the gap between legacy MS-DOS development environments and modern IDE-based reverse engineering workflows.

## License
MIT
