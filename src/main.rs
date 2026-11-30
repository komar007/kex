use itertools::Itertools;

mod ssh;

fn main() {
    let args = std::env::args().dropping(1).collect_vec();
    let args = args.iter().map(String::as_ref).collect_vec();
    println!("{:?}", ssh::parse(&args));
}
