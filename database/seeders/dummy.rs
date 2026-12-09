use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Category, Post, PostStatus, Setting, Tag, User};

// shortcut: data dummy, diganti konten asli bertahap (lihat PLAN.md).
#[seeder]
pub async fn dummy() -> laravel::Result<()> {
    let existing = User::query()
        .filter(User::email.eq("admin@infobanglibali.com".to_owned()))
        .first()
        .await?;
    if existing.is_some() {
        return Ok(());
    }

    let admin = create!(User::factory() {
        name: "Admin InfoBangli",
        email: "admin@infobanglibali.com",
        role: crate::models::Role::Admin,
    })
    .await?;
    let penulis = create!(User::factory() {
        name: "Penulis Dummy",
        email: "penulis@infobanglibali.com",
    })
    .await?;

    let channels = [
        ("Bangli Kota", "bangli-kota", "Kabar seputar kota Bangli."),
        ("Susut", "susut", "Kabar kecamatan Susut."),
        ("Tembuku", "tembuku", "Kabar kecamatan Tembuku."),
        ("Kintamani", "kintamani", "Kabar kecamatan Kintamani."),
        ("Kuliner", "kuliner", "Kuliner khas Bangli."),
        ("Budaya", "budaya", "Adat, tradisi, dan upacara."),
        ("Event", "event", "Acara dan kegiatan."),
    ];
    let mut categories = Vec::new();
    for (name, slug, description) in channels {
        categories.push(
            create!(Category {
                name: name.to_owned(),
                slug: slug.to_owned(),
                description: Some(description.to_owned()),
            })
            .await?,
        );
    }

    for (name, slug) in [
        ("danau-batur", "Danau Batur"),
        ("kopi-kintamani", "Kopi Kintamani"),
        ("upacara", "Upacara"),
        ("kuliner-bangli", "Kuliner Bangli"),
    ] {
        create!(Tag {
            name: name.to_owned(),
            slug: slug.to_owned(),
        })
        .await?;
    }

    let articles = [
        (
            3,
            "[DUMMY] Sunrise di Penelokan Kintamani ramai pengunjung",
            "sunrise-penelokan-kintamani-ramai",
            true,
        ),
        (
            4,
            "[DUMMY] 5 warung kopi legendaris di Bangli",
            "warung-kopi-legendaris-bangli",
            true,
        ),
        (
            5,
            "[DUMMY] Upacara Ngaben massal di desa adat Tembuku",
            "ngaben-massal-tembuku",
            true,
        ),
        (
            0,
            "[DUMMY] Pasar Kidul Bangli ditata ulang",
            "pasar-kidul-bangli-ditata",
            true,
        ),
        (
            1,
            "[DUMMY] Jalan Susut–Tembuku diperbaiki",
            "jalan-susut-tembuku-diperbaiki",
            true,
        ),
        (
            6,
            "[DUMMY] Festival budaya Bangli bulan depan",
            "festival-budaya-bangli",
            true,
        ),
        (2, "[DUMMY] Panen kopi Kintamani naik", "panen-kopi-kintamani", false),
        (
            3,
            "[DUMMY] Tips murah keliling Kintamani",
            "tips-murah-kintamani",
            false,
        ),
    ];
    for (channel, title, slug, published) in articles {
        let (status, published_at) = if published {
            (PostStatus::Published, Some(laravel::now()))
        } else {
            (PostStatus::Draft, None)
        };
        create!(Post {
            user: &penulis,
            category: &categories[channel],
            title: title.to_owned(),
            slug: slug.to_owned(),
            body: "Isi artikel dummy. Ganti dengan konten asli dari Instagram @infobanglibali.".to_owned(),
            excerpt: Some("Ringkasan dummy.".to_owned()),
            status: status,
            published_at: published_at,
        })
        .await?;
    }
    let _ = admin;

    for (key, value) in [
        ("whatsapp", "6280000000000"),
        ("instagram", "https://instagram.com/infobanglibali"),
        ("tagline", "Kabar Bangli dari Instagram ke web. [DUMMY]"),
    ] {
        create!(Setting {
            key: key.to_owned(),
            value: Some(value.to_owned()),
        })
        .await?;
    }

    Ok(())
}
