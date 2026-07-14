# Velum

> [!WARNING]
> This project is **EXPERIMENTAL**, you should not use it in production.

Velum is a **retained-mode UI library** for Rust that takes the best ideas from
the web ecosystem — declarative views, component encapsulation, design tokens,
rich text rendering — and rebuilds them from scratch with Rust's type system as
the foundation. It is not a thin wrapper over a web engine, nor a port of Dear
ImGui. It is purpose-built.

## Introduction

The architecture has several fundamental core choices:
- The **Element System** — each element is its own self-contained Elm
  architecture that can be nested without polluting parent message types.
- There is a DOM-like, reatained node tree and it's called the **Arbor**.
- All heap allocation is managed through **typed arenas** — `Box<dyn Fn>`
  scatter is replaced by coherent arena-indexed storage.
- Style class identifiers use **string interning**, making them cheap to copy,
  compare, and use from user code without boilerplate.
- The event system gains **query combinators** (inspired by Bevy) and
  first-class global key binding support.
- A unified **Asset Manager** handles images, fonts, `.lace` stylesheets, and
  Fluent bundles through one coherent API.

## Core Tenets

- **No runtime surprises** If it compiles, it is correct with respect to the
  UI contract. Style properties, event routing, and element composition are
  all type-checked.
- **Ownership over convenience** Velum does not hide ownership. Arenas are
  explicit, lifetimes are clear, and allocations are intentional.
- **Incremental everything** Style cascade, layout, and rendering all operate on
  dirty sets only. A change to one node does not invalidate the whole tree.
- **Separation of concerns** Application state (user's Model), UI state (Arbor),
  and draw state (DrawList) are fully separated and owned by distinct systems.
- **Composable without leaking** Nesting an element inside another never
  requires the parent to know the child's message type.


## License

Licensed under the MIT license, the `LICENSE` file or
<http://opensource.org/licenses/MIT>.

## Contribution

Feel free to contribute. *For the moment there is no documentation but it will
come.*

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you shall be licensed as above, without any
additional terms or conditions.
