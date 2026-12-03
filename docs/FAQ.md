# Frequently Asked Questions

### Why do `README.md`, `MANIFESTO.md`, and `PRACTICE.md` forbid colons, semicolons, and dashes?
Language models lean heavily on em dashes, colons, and semicolons to glue loose clauses together instead of writing direct declarative prose. Banning all 16 raw and NFKC-folded codepoints (`IP-2`) forces every sentence in the three primary texts to stand on clear syntax and immediately catches unedited model prose. Note that companion engineering docs under `docs/` only enforce the fleet-wide zero-dash (`U+2014` / `U+2013`) rule.

### Does `README.md` link to sibling repositories?
No. `README.md` names each sibling tool and the closed-round state its own README reports, without links, so no URL ever stands in the three primary texts. Sibling repository links live in [Related Tools](related-tools.md). That page is a companion doc, not one of the three primary texts.

### Why does `cargo install` fail on this repository?
The crate defines no binary target (`IP-12`). Its `Cargo.toml` declares a library only, with no `[[bin]]` section and no `src/main.rs`, so `cargo install` has no binary to install. The `publish = false` setting is unrelated, since it blocks `cargo publish` to a registry and plays no part in a local install. `impatient-programming` is a specification and document-guard repository, not an installable CLI tool (`IP-13`). Clone the repository to read the three documents locally or browse the zero-JavaScript web edition on GitHub Pages (`https://david-engelmann.github.io/impatient-programming/`).

### How are closed perfection rounds counted?
Under Principle 5 (`Count honestly`), a round counts only when a complete cycle of contract definition, implementation, local gate pass, three independent reviews (specification, standards, red-team), and owner verification has closed on `main`. Sub-steps, drafts, and unmerged passes never increment the round count.
