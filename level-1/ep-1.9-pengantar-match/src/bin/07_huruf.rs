// Vokal atau konsonan
fn main() {
    for huruf in ['a', 'k', 'Z'] {
        let jenis = match huruf {
            'a' | 'i' | 'u' | 'e' | 'o' => "vokal",
            'a'..='z' => "konsonan",
            _ => "bukan huruf kecil",
        };
        println!("{huruf}: {jenis}");
    }
}
