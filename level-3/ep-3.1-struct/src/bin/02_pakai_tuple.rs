// Data jadi satu, tapi isinya cuma bernomor
fn main() {
    let alfira = (String::from("Alfira"), 37, String::from("Malang"));
    // .0 itu nama, .1 itu umur, .2 itu daerah... semoga ingat
    println!("{} tinggal di {}", alfira.0, alfira.2);
}
