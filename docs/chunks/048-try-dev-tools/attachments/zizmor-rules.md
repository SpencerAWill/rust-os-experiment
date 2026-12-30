# zizmor 1.31.1 against each check-workflows rule
Commit cb51e89. One scratch workflow per rule; arguments as `cargo xtask zizmor` (offline, no config, strict and full collection, default persona). A clean base workflow reports nothing.

| Rule | Case | Flagged by default | Audit (auditor persona where not default) |
|---|---|---|---|
| 1 pinned uses | action at a tag | yes | unpinned-uses |
| 1 pinned uses | docker:// with no digest | no | unpinned-images (auditor) |
| 2 top-level permissions | block absent | yes | excessive-permissions |
| 3 persist-credentials | not set | yes | artipacked |
| 4 pull_request_target | trigger used | yes | dangerous-triggers |
| 5 no top-level write | contents: write | no | excessive-permissions (auditor) |
| 5 no write-all | write-all | no | excessive-permissions (auditor) |
| 5 job write allowlist | job contents: write | no | none; only undocumented-permissions (auditor), which is not about the grant |
| 6 ci-pass aggregate | needs: [] | no | none seen |
| 7 tee needs shell: bash | cargo test piped to tee | no | none seen |

At the auditor persona, rules 6 and 7 get only concurrency-limits, which the base gets too. A warning or error makes zizmor exit non-zero (13 or 14).
