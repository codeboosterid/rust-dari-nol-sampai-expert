// Pola rentang untuk grade nilai
fn main() {
    let nilai = 78;
    let grade = match nilai {
        85..=100 => 'A',
        70..=84 => 'B',
        55..=69 => 'C',
        0..=54 => 'D',
        _ => '?', // di luar 0 sampai 100
    };
    println!("Nilai {nilai}: grade {grade}");
}
