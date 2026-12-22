// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Builder kartu nama Ruslan, pemilik warung di depan gerbang. Lihat method jabatan baik-baik.
// Kalau ditolak, perbaiki dengan menambah satu kata.
// Bonus: tambah method daerah, lalu buat kartu Ruslan dari Samarinda.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
#[derive(Debug)]
struct Kartu {
    nama: String,
    daerah: String,
    jabatan: String,
}

struct KartuBuilder {
    nama: String,
    daerah: String,
    jabatan: String,
}

impl KartuBuilder {
    fn baru(nama: &str) -> Self {
        Self {
            nama: String::from(nama),
            daerah: String::from("-"),
            jabatan: String::from("-"),
        }
    }

    fn jabatan(self, j: &str) -> Self {
        self.jabatan = String::from(j);
        self
    }

    fn buat(self) -> Kartu {
        Kartu {
            nama: self.nama,
            daerah: self.daerah,
            jabatan: self.jabatan,
        }
    }
}

fn main() {
    let k = KartuBuilder::baru("Ruslan")
        .jabatan("Pemilik warung")
        .buat();
    println!("{:?}", k);
}
