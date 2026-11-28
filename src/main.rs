use pcap::{Capture, Direction, Error};

fn main() {
    let interface = "en0";

    print!("Starting packet capture on interface {}\n", interface);
    let mut capture = match Capture::from_device(interface).and_then(|capture| capture.open()) {
        Ok(capture) => capture,
        Err(err) => {
            eprintln!("Error creating capture: {}", err);
            return;
        }
    };
    match capture.direction(Direction::Out) {
        Ok(_) => {}
        Err(err) => {
            eprintln!("Error setting direction: {}", err);
            return;
        }
    };
    loop {
        match capture.next_packet() {
            Ok(packet) => {
                // println!("Captured packet: {:?}", packet);
                let bytes = packet.data;
                // print!("{:?}", packet.header);
                println!("Captured {} bytes", bytes.len());
                match etherparse::PacketHeaders::from_ethernet_slice(&bytes) {
                    Ok(headers) => {
                        print!("=============================\n");
                        println!("Link      {:?}", headers.link);
                        println!("Network   {:?}", headers.net);
                        println!("Transport {:?}", headers.transport);
                    }
                    Err(err) => {
                        eprintln!("Error parsing packet headers: {}", err);
                    }
                }
            }
            Err(Error::TimeoutExpired) => {
                println!("Timeout expired, retrying...");
                continue;
            }
            Err(err) => {
                eprintln!("Error capturing packet: {}", err);
                break;
            }
        }
    }
}
