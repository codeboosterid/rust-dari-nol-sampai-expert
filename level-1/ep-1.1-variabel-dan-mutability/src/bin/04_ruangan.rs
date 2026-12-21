// Variabel di dalam blok {} hanya hidup di ruangan itu
fn main() {
    let suhu = 30;
    {
        // masuk ruangan baru
        let suhu = suhu + 5;
        println!("Di dalam ruangan: {suhu}");
    } // keluar ruangan: dibereskan
    println!("Di luar: {suhu}");
}
