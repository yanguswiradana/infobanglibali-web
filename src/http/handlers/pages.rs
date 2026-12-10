use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

fn page(title: &str, body: &str) -> laravel::Result<Page> {
    head::merge(Head::new().title(title));

    Ok(inertia::render(
        "Static/Show",
        props! { title, body },
    ))
}

pub async fn tentang() -> laravel::Result<Page> {
    page(
        "Tentang",
        "InfoBangliBali adalah media informasi hyperlokal Kabupaten Bangli, Bali. Berawal dari akun Instagram @infobanglibali, kami mengarsipkan kabar Bangli — berita desa, upacara adat, agenda komunitas, kuliner, budaya, dan event — agar mudah ditemukan lewat pencarian dan tersimpan rapi di web.\n\nKami mengabarkan dengan gaya yang lugas, informatif, dan ramah, dengan sentuhan lokal Bali.",
    )
}

pub async fn redaksi() -> laravel::Result<Page> {
    page(
        "Redaksi",
        "InfoBangliBali dikelola redaksi kecil di Bangli.\n\nPunya kabar, foto, atau video dari desa Anda? Kirim melalui WhatsApp atau DM Instagram kami. Cantumkan lokasi, tanggal kejadian, dan nama pengirim agar bisa diverifikasi.",
    )
}

pub async fn kontak() -> laravel::Result<Page> {
    page(
        "Kontak",
        "Hubungi redaksi InfoBangliBali melalui WhatsApp atau Instagram. Nomor dan tautan resmi tertera di bagian bawah setiap halaman (diambil dari pengaturan situs).",
    )
}

pub async fn media_partner() -> laravel::Result<Page> {
    page(
        "Media Partner",
        "Jadikan acara Anda diliput InfoBangliBali: pengumuman event, paid promote, dan liputan kegiatan di Bangli dan Bali.\n\nPaket dan harga menyesuaikan kebutuhan — hubungi kami via WhatsApp (nomor resmi di bagian bawah halaman) dengan format: nama acara, tanggal, lokasi, dan kebutuhan publikasi.\n\nSyarat materi: poster/flyer jelas, caption siap tayang, dan info kontak panitia.",
    )
}
