# schain-resolver

Resolve symlink chains and report cycles without touching the target file.

```sh
cargo run -- /usr/bin/python3
```

The resolver follows relative and absolute links, stops at a configurable hop limit, and prints the final path. Cycles return a non-zero exit code with the loop members.

Use `--max-hops N` to cap traversal. A relative link is joined to the directory containing the link before it is followed.
