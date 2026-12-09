use laravel::config::Env;
use laravel::db::is_unique_violation;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_rust_benefit::{Benefit, BenefitServiceProvider, Locales, Translations};

fn app() -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            ("APP_AVAILABLE_LOCALES", "en,pt_BR"),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
        ]))
        .with_providers(|providers| {
            providers.add(BenefitServiceProvider);
        })
        .refresh_database()
        .create()
}

async fn benefit(slug: &str, name: Translations) -> laravel::Result<Benefit> {
    let description = Translations::from([("en", "No shipping costs.")]);
    create!(Benefit {
        name,
        description,
        slug: slug.to_owned(),
    })
    .await
}

#[tokio::test]
async fn registers_the_locales_config() {
    app()
        .scope(async || {
            let locales = Locales::current();
            assert_eq!(locales.available, ["en", "pt_BR"]);
            assert_eq!(locales.fallback, "en");
        })
        .await;
}

#[tokio::test]
async fn stores_and_retrieves_translations_per_locale() {
    app()
        .scope(async || {
            let name = Translations::from([("en", "Free Shipping"), ("pt_BR", "Frete Grátis")]);
            let description = Translations::from([
                ("en", "No shipping costs."),
                ("pt_BR", "Sem custo de frete."),
            ]);
            let created = create!(Benefit {
                name,
                description,
                slug: "free-shipping",
            })
            .await?;
            let b = Benefit::find(created.id).await?.unwrap();
            assert_eq!(b.name.get("en"), Some("Free Shipping"));
            assert_eq!(b.name.get("pt_BR"), Some("Frete Grátis"));
            assert_eq!(
                b.description.translate("pt_BR"),
                Some("Sem custo de frete.")
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn falls_back_to_the_fallback_locale() {
    app()
        .scope(async || {
            let b = benefit(
                "free-shipping",
                Translations::from([("en", "Free Shipping")]),
            )
            .await?;
            let b = Benefit::find(b.id).await?.unwrap();
            assert_eq!(b.name.get("es"), None);
            assert_eq!(b.name.translate("es"), Some("Free Shipping"));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn finds_by_a_unique_slug() {
    app()
        .scope(async || {
            let b = benefit("free-shipping", Translations::from([("en", "A")])).await?;
            assert_eq!(
                Benefit::find_by_slug("free-shipping").await?.map(|b| b.id),
                Some(b.id)
            );
            assert!(Benefit::find_by_slug("nope").await?.is_none());
            let err = benefit("free-shipping", Translations::from([("en", "B")]))
                .await
                .unwrap_err();
            assert!(is_unique_violation(&err), "{err}");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
