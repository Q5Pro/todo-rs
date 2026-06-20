# ✅ todo-rs

Hızlı, terminal tabanlı bir todo listesi yöneticisi, Rust ile yazılmış.
Görevler `~/.todo-rs.json` dosyasında saklanır. Harici bağımlılık
yoktur — JSON serileştirme/ayrıştırma elle (minimal) yazılmıştır.

## Özellikler

- ➕ Hızlı görev ekleme, öncelik etiketi ile (`high`/`normal`/`low`)
- 📋 Renkli liste görünümü (öncelik bazlı renklendirme)
- 🔍 Sadece bekleyen görevleri filtreleme
- ✔️ Görev tamamlama (silmeden, üstü çizili olarak gösterilir)
- 🗑️ Görev silme
- 🧹 Tamamlanmış görevleri toplu temizleme
- 🪶 Sıfır harici bağımlılık (serde dahil değil — JSON elle işlenir)
- 🔒 Özel karakterleri (tırnak, virgül, yeni satır) güvenle işleme

## Kurulum

```bash
cargo build --release
# Derlenen ikili dosya: target/release/todo-rs
```

## Kullanım

```bash
# Görev ekle
todo-rs add "Sütü al"

# Öncelikli görev ekle
todo-rs add "Rapor yaz" --priority high

# Tüm görevleri listele
todo-rs list

# Sadece bekleyenleri listele
todo-rs list --pending

# Görevi tamamlandı işaretle
todo-rs done 2

# Görevi sil
todo-rs remove 3

# Tamamlanmış görevleri temizle
todo-rs clear-done
```

| Komut | Açıklama |
|---|---|
| `add "<görev>" [--priority high\|normal\|low]` | Görev ekle |
| `list [--pending]` | Listele |
| `done <id>` | Tamamlandı işaretle |
| `remove <id>` | Sil |
| `clear-done` | Tamamlanmış görevleri temizle |

## Örnek çıktı

```
[ ] #1   normal Sütü al
[x] #2   high   Rapor yaz
[ ] #3   low    Kitap oku
```

## Neden harici JSON kütüphanesi (serde) kullanılmadı?

Bu proje, **bağımlılıksız** kalmayı bilinçli bir tasarım hedefi olarak
seçti — `cargo build` hiçbir crate indirmeden, anında çalışır. JSON
serileştirme/ayrıştırma, bu programın ürettiği basit veri yapısı için
elle yazılmıştır (genel amaçlı bir JSON parser değildir, ama tırnak,
virgül, kaçış karakterleri gibi yaygın kenar durumlarını doğru
yönetir).

Üretim kalitesinde, genel amaçlı bir JSON ihtiyacı için elbette
[serde_json](https://docs.rs/serde_json/) gibi olgun kütüphaneler
tercih edilmelidir — bu proje eğitim/hafiflik amaçlı bir tercih olarak
elle yazımı seçmiştir.

## Lisans

MIT


---

> Made in [discord.gg/codeshare](https://discord.gg/codeshare) · [astra-dev.com.tr](https://astra-dev.com.tr)
