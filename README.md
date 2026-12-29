# Memphis-Agora-Worker (private prototype)

Original Rust synthetic worker for the Memphis-Agora commerce-domain prototype. Reads one bounded, versioned JSON job from stdin and writes one deterministic JSON receipt. No arbitrary commands, network, file actions, credentials or merchant side effects. Does not connect to Memphis or implement business authorization. An accepted fixture receipt does not prove a real operation occurred. See Memphis-Agora's `contracts/worker-v1.md` for the shared v1 shape. Only `prepare_production` is supported.

```
cargo test --locked --offline
cargo build --locked --offline
printf '%s\n' '{"version":1,"tenant":"demo-a","job_id":"O-1","order_id":"O-1","kind":"prepare_production"}' | target/debug/memphis-agora-worker
```

Next: validated, authenticated domain-specific adapter contracts; no competing Collective coordination implementation. Real order processing and payments are out of scope until separate acceptance.
