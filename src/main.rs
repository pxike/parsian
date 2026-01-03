mod log_entry;
mod exercises;
use log_entry::parse_file;

fn main() {
    let contents = std::fs::read_to_string("sample.log").unwrap();
    // We need a mutable vector for the first exercise
    let mut entries = parse_file(&contents);

    println!("--- Original Entries ---");
    for entry in &entries {
        println!("{:?}", entry);
    }

    // Exercise 1: Anonymize IPs
    println!("\n--- Exercise 1: Anonymizing IPs ---");
    exercises::anonymize_ips(&mut entries);
    for entry in &entries {
        println!("IP: {}", entry.ip_address);
    }

    // Exercise 2: Group by IP
    println!("\n--- Exercise 2: Grouping by IP ---");
    // Note: All IPs are REDACTED now, so they should all be in one group!
    let grouped = exercises::group_by_ip(&entries);
    for (ip, group) in grouped {
        println!("IP: {} has {} entries", ip, group.len());
    }

    // Exercise 3: Lifetime Intersection
    println!("\n--- Exercise 3: Lifetime Intersection ---");
    if entries.len() >= 2 {
        let entry1 = &entries[0];
        let entry2 = &entries[1];
        
        // In this simple case, they have the same lifetime, but the function signature 
        // ensures it would work even if they didn't.
        let worse = exercises::get_worse_error(entry1, entry2);
        println!("Worse error between #1 and #2: {:?}", worse);
    }
}