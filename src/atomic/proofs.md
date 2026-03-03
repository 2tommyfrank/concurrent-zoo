# `Atomic` invariants

The builtin atomic must always logically contain a valid value of type `T`, which can be obtained by calling `Atom::from_primitive` on the contents of the `BuiltinAtomic`. Due to the `Drop` impl, this type logically owns a `T`, so it is sufficient to ensure that only valid values are stored to the builtin atomic, and that those values are not referenced while contained in the builtin atomic.

## `new`

The builtin atomic is initialized with `primitive`, the primitive representation of `value`, which can no longer be referenced after the `mem::forget` call.

## `swap`

The `new` value remains valid and can no longer be referenced after the `mem::forget` call.

## `compare_exchange` and `compare_exchange_weak`

If `new` successfully replaces the contained value, it is immediately forgotten and so cannot be referenced.

## `store` and `set`

The `new` value cannot be invalidated since it does not implement `Drop`.

## Bitwise and numeric `fetch_update` operations

The `value` cannot be invalidated since it does not implement `Drop`.
