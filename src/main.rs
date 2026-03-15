use std::env;
use std::net::IpAddr;
use surge_ping::{Client, Config, PingIdentifier, PingSequence};

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("Usage: checkalive <ip>");
        return;
    }
    let ip = &args[1];

    // Parse the input as an IP address

    let valid_ip = match ip.trim().parse::<IpAddr>() {
        Ok(valid_ip) => valid_ip,
        Err(_) => {
            println!("Invalid IP address");
            return;
        }
    };

    println!("Valid IP address: {}", valid_ip);

    //pring the systems
    let client = Client::new(&Config::default()).unwrap();
    let mut pinger = client.pinger(valid_ip, PingIdentifier(0)).await;
    for seq in 0..4 {
        match pinger.ping(PingSequence(seq), &[0]).await {
            Ok((packet, duration)) => {
                println!("Ping success ")
            }
            Err(e) => println!("Ping error: {:?}", e),
        }
    }
}
