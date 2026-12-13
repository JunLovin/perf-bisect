# Security policy

## Supported versions

Only the latest release receives fixes.

## Reporting a vulnerability

Please report vulnerabilities privately through [GitHub's private vulnerability reporting](https://github.com/JunLovin/perf-bisect/security/advisories/new) instead of opening a public issue. Include steps to reproduce the problem and the version or action ref you used.

I aim to reply within a week. Once a fix is ready, it ships in a new release together with the advisory.

## Scope

perf-bisect runs the commands it is given, so benchmarking a pull request runs that pull request's code. The action is built for the `pull_request` event, where workflows triggered from forks get a read-only token and no secrets. Workflows that use `pull_request_target`, or that pass secrets to the benchmark step, give untrusted code access this project can't protect.
