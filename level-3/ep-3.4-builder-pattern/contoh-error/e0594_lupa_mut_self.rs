// SENGAJA ERROR (E0594): mengubah field tanpa mut self.
struct PesananBuilder {
    pedas: u8,
}

impl PesananBuilder {
    fn pedas(self, level: u8) -> Self {
        self.pedas = level;
        self
    }
}

fn main() {}
