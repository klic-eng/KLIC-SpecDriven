## Exit Codes

| Code | Meaning | CI/CD Action |
|------|---------|--------------|
| 0 | All gates passed | Continue to merge |
| 1 | One or more gates failed | Block merge, show failures |
| 2 | Build failed | Stop pipeline |
| 3 | Tests failed | Stop pipeline |
| 4 | Lint failed | Stop pipeline |
| 5 | Coverage below threshold | Stop pipeline |
| 6 | Spec compliance failed | Stop pipeline |
| 7 | Security issues found | Stop pipeline |
| 8 | Secrets detected | Stop pipeline |

