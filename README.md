<p align="center"><img src="assets/logo.svg" alt="Convext" width="128" height="128" /></p>

# Convext

GNOME Dosyalar (Nautilus) için çevrimdışı dosya dönüştürücü. Dosyaya sağ tıkla, **Convext Menü**
üzerinden formatı seç; sonuç aynı klasöre `ad_convext.uzantı` olarak yazılır.
Var olan dosyaların üstüne asla yazılmaz.

## Dönüştürmeler

| Tür | Kaynak | Hedef |
| --- | --- | --- |
| Görsel | png jpg webp gif bmp tiff svg heic avif ico | png jpg webp avif heic gif bmp tiff ico pdf |
| Video | mp4 mov mkv webm avi wmv flv m4v | mp4 mov mkv webm avi gif mp3 |
| Ses | mp3 wav flac m4a aac ogg opus aiff wma | mp3 wav flac m4a aac ogg opus aiff |
| PDF | pdf | docx txt md html epub png jpg |
| Belge | docx doc odt pages md txt rtf html epub* | pdf docx odt epub md txt html png jpg |
| Tablo | csv tsv xlsx xls ods numbers | xlsx ods csv pdf html md |
| Sunum | pptx ppt odp key | pdf pptx odp png jpg |
| Altyazı | srt vtt ass sub | vtt srt txt |

\* EPUB kaynağı için `pandoc` gerekir.

## Kurulum

Terminale yapıştır:

```bash
curl -fsSL https://raw.githubusercontent.com/ensignalp/convext/main/install.sh | bash
```

Bitince menüyü görmek için dosya yöneticisini yeniden başlat: `nautilus -q`

Betik yalnız eksik paketleri kurar (bunun için `sudo` parolası isteyebilir), gerekirse Rust'ı
`rustup` ile kurar, Convext'i derleyip `~/.local/bin` içine yerleştirir. Güncellemek için aynı
komutu yeniden çalıştır. Fedora, Debian/Ubuntu, Arch ve openSUSE paket adları tanımlıdır.

Kaldırmak için:

```bash
curl -fsSL https://raw.githubusercontent.com/ensignalp/convext/main/uninstall.sh | bash
```

## Komut satırı

```bash
convext --convext IMG_CONVERT:webp foto.png
convext --quiet --convext DOC_CONVERT:pdf rapor.docx
```

Türler: `IMG` `VID` `AUD` `PDF` `DOC` `SHEET` `SLIDES` `SUB`.

## Ayarlar

`~/.config/convext/config.toml`:

```toml
default_output_suffix = "_convext"
auto_reveal_in_file_manager = true
```

## Test

```bash
cargo test
python3 tests/matrix.py target/debug/convext
```

İkinci komut menüdeki her dönüştürmeyi örnek dosyalarla çalıştırır.
