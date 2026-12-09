![Laravel Rust Benefit](banners/laravel-rust-benefit.png)

# Laravel Rust Benefit

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-benefit?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-benefit/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-benefit/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-benefit/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-benefit?style=flat-square)](LICENSE.md)

Translatable benefits for [Laravel for Rust](https://laravel.com/rust): one `benefits` table with a translatable name and description, a unique slug and a locale fallback.

Rust port of [jeffersongoncalves/laravel-benefit](https://github.com/jeffersongoncalves/laravel-benefit).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## How it differs from the PHP package

- spatie/laravel-translatable is replaced by [`Translations`](src/translations.rs): the column is the same JSON locale map (`{"en":"..","pt_BR":".."}`), so a database shared with the PHP app reads the same.
- The table name is fixed (`benefits`): the PHP `benefit.table_names` config is not ported.
- The slug route key is `Benefit::find_by_slug(slug)`.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-benefit = "0.1"
```

```rust
use laravel_rust_benefit::BenefitServiceProvider;

.with_providers(|providers| {
    providers.add(BenefitServiceProvider);
})
```

The provider registers the migration and the locales config.

| Env | Default | What it does |
|---|---|---|
| `APP_AVAILABLE_LOCALES` | | Comma list of the translatable locales, e.g. `en,pt_BR` |
| `APP_LOCALE` | `en` | The only locale when `APP_AVAILABLE_LOCALES` is empty |
| `APP_FALLBACK_LOCALE` | `en` | Tried when a locale has no text |

## Usage

```rust
use laravel::model::create;
use laravel_rust_benefit::{Benefit, Locales, Translations};

let name = Translations::from([("en", "Free Shipping"), ("pt_BR", "Frete Grátis")]);
let description = Translations::from([("en", "No shipping costs.")]);
create!(Benefit { name, description, slug: "free-shipping" }).await?;

let benefit = Benefit::find_by_slug("free-shipping").await?.unwrap();
// "pt_BR" missing → APP_FALLBACK_LOCALE → any non-empty text
let text = benefit.description.translate("pt_BR").unwrap_or_default();

let locales = Locales::current().available; // for your admin form
```

`Translations` has `get(locale)` (exact, no fallback), `set(locale, text)`, `locales()`, `translate(locale)` and `translate_with(locale, fallback)` (no app context needed).

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
