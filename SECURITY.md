# Security

The current 0.1 branch is the maintenance target. For sensitive reports use the repository Security tab if private reporting is enabled. Otherwise ask the maintainer for a private contact channel without disclosing details. Keep exploit details and user data out of public issues. Supply version, platform, minimal reproduction, impact and mitigations. Maintainers should reproduce privately, coordinate a fix and disclose after users can update.

Themes are data only. Load files of reasonable size from trusted locations. Buffer dimensions supplied directly to core must fit available memory. The runtime rejects more than two million cells. Control bytes are filtered before grid storage. No telemetry or executable plugins are included. Only replay trusted terminal recordings.

Session cleanup is best effort during normal return and panic unwinding. Abort, SIGKILL, a lost terminal or a broken output stream can prevent recovery. On Unix, if needed, type `stty sane` followed by Enter and run `reset`. Avoid concurrent writers during a session.
