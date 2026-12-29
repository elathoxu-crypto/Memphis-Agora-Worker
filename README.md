# Memphis-Agora-Worker (private prototype)

Original Rust synthetic worker for the Memphis-Agora commerce-domain prototype. Reads one bounded, versioned JSON job from stdin and writes one deterministic JSON receipt. No arbitrary commands, network, file actions, credentials or merchant side effects. Does not connect to Memphis or implement business authorization. An accepted fixture receipt does not prove a real operation occurred. See Memphis-Agora's `contracts/worker-v1.md` for the shared v1 shape. Only `prepare_production` is supported.

```
cargo test --locked --offline
cargo build --locked --offline
printf '%s\n' '{"version":1,"tenant":"demo-a","job_id":"O-1","order_id":"O-1","kind":"prepare_production"}' | target/debug/memphis-agora-worker
```

Next: validated, authenticated domain-specific adapter contracts; no competing Collective coordination implementation. Real order processing and payments are out of scope until separate acceptance.

## Neutral v2 fixture

The worker also validates explicitly typed neutral shipment, pickup, reservation, digital-delivery or custom-preparation fixtures with unit and offer revision. Returns `validated_fixture`, not a declaration that an external operation happened. V1 is unchanged. The shared `src/fulfillment_v2.rs` must stay byte-identical to Agora's contract module; see its `contracts/worker-v2.md`. No new provider, transport or permission.

## License

This project is licensed under the [Apache License 2.0](LICENSE). Third-party dependencies retain their respective licenses.
