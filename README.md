Mixing primary integers and atomics, with both methods and behaviors

Can replace primary integers/atomics relatively painlessly

Implemented Traits e.g:

- [`Clone`] [`FromStr`] [`Eq`] [`Hash`] etc

Cannot Implemented Traits e.g:

- [`Copy`]: Because atomics ([`UnsafeCell`]) not implemented [`Copy`], so can't implement
- [`Borrow<u*/i*/bool>`]: Because data wrapped by `UnsafeCell`, so needed soundness

[`UnsafeCell`]: https://doc.rust-lang.org/std/cell/struct.UnsafeCell.html
[`Borrow<u*/i*/bool>`]: https://doc.rust-lang.org/std/borrow/trait.Borrow.html

This crate brings atomic types into upper level applications rather than lower level implementations

Use module implicit [`Ordering`] instead of passing it in when calling

[`Ordering`]: https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html

Examples
-------------------------------------------------------------------------------
[`AtomicU32`] without [`Clone`] etc implement, can't compile:

```rust,compile_fail
#[derive(Clone)]
struct Data {
    counter: core::sync::atomic::AtomicU32,
}
```

Use this crate, implemented more traits, similar to primary [`u32`]:

```rust
#[derive(Clone)]
struct Data {
    counter: primary_atomic::relaxed::AtomicU32,
}
```

[`AtomicU32`]: https://doc.rust-lang.org/std/sync/atomic/type.AtomicU32.html

-------------------------------------------------------------------------------

| `atomic::AtomicU8`                                | `primary_atomic::relaxed::AtomicU8`               |
| ---                                               | ---                                               |
| `AtomicU8::new(2)`                                | `AtomicU8::new(2)`                                |
| `num.fetch_add(2, Ordering::Relaxed)`             | `num.apply_add(2)`                                |
| `*num.get_mut() += 2`                             | `num += 2`                                        |
| `num.load(Ordering::Relaxed) + 2`                 | `num + 2`                                         |
| `AtomicU8::new(num.load(Ordering::Relaxed))`      | `num.clone()`                                     |
| `format!("{:x}", num.load(Ordering::Relaxed))`    | `format!("{num:x}")`                              |
| `num.parse::<u8>().map(AtomicU8::new)`            | `num.parse::<AtomicU8>()`                         |
| `f(num.load(Ordering::Relaxed))`                  | `f(num.get())`                                    |
