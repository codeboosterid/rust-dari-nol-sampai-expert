// Slice juga bisa dari array
fn rata_rata(nilai: &[i32]) -> i32 {
    let mut total = 0;
    for n in nilai {
        total += n;
    }
    total / nilai.len() as i32
}

fn main() {
    let ujian = [80, 90, 75, 60, 95];
    println!("semua : {}", rata_rata(&ujian));
    println!("tengah: {}", rata_rata(&ujian[1..4]));
}
