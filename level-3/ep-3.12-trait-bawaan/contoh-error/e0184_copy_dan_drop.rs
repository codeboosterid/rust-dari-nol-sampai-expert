// SENGAJA ERROR (E0184): copy dan Drop di tipe yang sama.
#[derive(Clone, Copy)]
struct Harga(u32);

impl Drop for Harga {
    fn drop(&mut self) {
        println!("Rp{} dibuang", self.0);
    }
}

fn main() {}
