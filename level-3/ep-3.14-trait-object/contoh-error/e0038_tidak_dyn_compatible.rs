// SENGAJA ERROR (E0038): trait yang mengembalikan Self tidak bisa jadi dyn.
trait Gandakan {
    fn gandakan(&self) -> Self;
}

struct Kue;

impl Gandakan for Kue {
    fn gandakan(&self) -> Self {
        Kue
    }
}

fn main() {
    let k: &dyn Gandakan = &Kue;
}
