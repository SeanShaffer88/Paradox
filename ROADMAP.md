# Paradox roadmap

[Windows x64 preview](https://github.com/SeanShaffer88/Paradox/releases/tag/v0.1.1) · [Guide and limits](README.md)

Paradox records and compares the standard input and output of a command. The preview can inspect a saved trace without running the program or printing the recorded content.

## Next

1. Test the packaged commands with small Windows fixtures that cover binary output, errors, and mismatches.
2. Verify that truncated, damaged, or oversized traces stop with a clear error and do not run a program during inspection.
3. Document a short example that records, inspects, and compares a trusted fixture. Keep native instruction replay and sandboxing outside the preview scope.
