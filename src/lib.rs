//! Translatable benefits for Laravel for Rust.
//!
//! One table, `benefits`. The name and description are JSON locale maps ([`Translations`]),
//! the same storage as the PHP package.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::model::model;
use laravel::time::Timestamp;

mod translations;

pub use translations::{Locales, Translations};

/// A benefit, routed by `slug`.
#[model(table = "benefits")]
pub struct Benefit {
    pub id: i64,
    pub name: Translations,
    pub description: Translations,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Benefit {
    /// The benefit with this slug (the PHP route key).
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    pub async fn find_by_slug(slug: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::slug.eq(slug.to_owned()))
            .first()
            .await
    }
}

/// Registers the [`Locales`] config and the migration.
pub struct BenefitServiceProvider;

impl ServiceProvider for BenefitServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(Locales::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

laravel::db::migrations!(fn migrations = "database/migrations");
