# Security Policy

## Scope

`cadatum-dwg` and `cadatum-dwg2dxf` parse untrusted binary DWG and text DXF files. Memory safety bugs, panics on crafted inputs, unbounded memory allocations, infinite loops, and path-traversal or partial-write bugs in `cadatum-dwg2dxf` are in scope.

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for suspected security vulnerabilities or denial-of-service crashes on untrusted inputs.

Instead:
1. Use **GitHub Private Vulnerability Reporting** (Security tab → *Report a vulnerability*) once enabled on this repository, **or**
2. Email **hello@cadatum.app** with:
   - A description of the issue and impact
   - A minimal synthetic reproducer (please do not send confidential client drawings)
   - The `cadatum-dwg` commit SHA or release tag tested

We will acknowledge receipt and coordinate a fix before public disclosure.
