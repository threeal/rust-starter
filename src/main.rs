//! A command-line interface for generating a Fibonacci sequence.

fn main() {
    let matches = clap::Command::new("bonacci")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Generate a Fibonacci sequence with the given number of terms")
        .arg(
            clap::arg!([n] "The number of terms")
                .value_parser(clap::value_parser!(usize))
                .required(true),
        )
        .get_matches();

    let n = *matches.get_one::<usize>("n").expect("n is required");
    let output = bonacci::fibonacci_sequence(n)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ");

    println!("{output}");
}
