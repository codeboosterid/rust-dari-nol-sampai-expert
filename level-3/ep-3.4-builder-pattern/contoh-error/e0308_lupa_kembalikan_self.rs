// SENGAJA ERROR (E0308): method builder lupa mengembalikan self.
struct PesananBuilder {
    pedas: u8,
}

impl PesananBuilder {
    fn pedas(mut self, level: u8) -> Self {
        self.pedas = level;
    }
}

fn main() {}
