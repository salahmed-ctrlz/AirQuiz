//! Prints what AirQuiz sees: `cargo run -p airquiz-net --example networks`.

fn main() {
    let started = std::time::Instant::now();
    for network in airquiz_net::interfaces() {
        println!(
            "{:<9} {:<16} usable={:<5} recommended={:<5} {} ({})",
            format!("{:?}", network.kind),
            network.address,
            network.usable,
            network.recommended,
            network.label,
            network.adapter,
        );
    }
    println!("in {:?}", started.elapsed());
}
