use crate::log_entry::LogEntry;
use std::collections::HashMap;

// =================================================================================
// Exercise 1: The Redactor (Mutable References & Static Lifetimes)
// =================================================================================
// Goal: Modify the data in place using mutable references.
// 
// Challenge: 
// 1. The function takes `&mut [LogEntry]`.
// 2. Iterate over the entries and change the `ip_address` of every entry to "REDACTED".
// 3. Question to ponder: Why does "REDACTED" work? 
//    Try changing it to `&format!("192.168.x.x")` and see what happens.
pub fn anonymize_ips(entries: &mut [LogEntry]) {
    entries.iter_mut().for_each(|entry| {
        entry.ip_address = "REDACTED";
    });
}

// =================================================================================
// Exercise 2: The Session Grouper (References to References)
// =================================================================================
// Goal: Create a complex data structure holding references to your original data.
//
// Challenge:
// We want to group entries by their IP address.
// The return type is a HashMap where:
// - Key is the IP address (&'a str)
// - Value is a list of references to the entries (Vec<&'a LogEntry<'a>>)
//
// Note how the lifetimes propagate. We are returning references to the data passed in.
pub fn group_by_ip<'a>(entries: &'a [LogEntry<'a>]) -> HashMap<&'a str, Vec<&'a LogEntry<'a>>> {
    let mut map: HashMap<&'a str, Vec<&'a LogEntry<'a>>> = HashMap::new();

    for entry in entries {
        match map.get_mut(entry.ip_address) {
            Some(list) => list.push(entry),
            None => {
                map.insert(entry.ip_address, vec![entry]);
            }
        }

    }
    // TODO: Implement this
    map
}

// =================================================================================
// Exercise 3: The Lifetime Intersection (The "Hard" One)
// =================================================================================
// Goal: Dealing with two DIFFERENT lifetimes.
//
// Scenario: 
// Imagine we have two different log files loaded in memory (file A and file B).
// They have different lifetimes 'a and 'b.
//
// Challenge:
// 1. Implement this function to return the entry with the higher `status_code`.
// 2. The current function signature forces the return type to be `'a`.
//    If `entry2` (which is `'b`) is bigger, can you return it?
// 3. Fix the function signature so it compiles and allows returning either entry.
//    Hint: You need to find the "intersection" (the shorter) of the two lifetimes.
pub fn get_worse_error<'a, 'b>(
    entry1: &'a LogEntry<'a>,
    entry2: &'b LogEntry<'b>
) -> Option<&'a LogEntry<'a>> where 'b: 'a {
    if entry1.status_code >= entry2.status_code {
        Some(entry1)
    } else {
        Some(entry2)
    }
}

// =================================================================================
// Exercise 4: The Mutability Trap (The "Impossible" Code)
// =================================================================================
// Goal: Understand why you can't hold a reference while mutating the container.
//
// Scenario:
// We want to find the first "ERROR" in the list, and if we find it, we want to 
// append a new log entry to the list saying "Analysis Complete".
//
// Challenge:
// 1. Uncomment the code inside the function.
// 2. Observe the compiler error. It will complain about `entries` being borrowed 
//    immutably (by `found`) and mutably (by `push`) at the same time.
// 3. Fix it! 
//    Constraint: You CANNOT clone the `found` entry. 
//    Hint: Do you really need to hold the reference to `found` while you push?
//    Or can you extract the information you need (like the index) first?
pub fn append_analysis(entries: &mut Vec<LogEntry>) {
    // UNCOMMENT THIS BLOCK:
    let found = entries.iter().find(|e| e.status == "ERROR");
    if let Some(error_entry) = found {
        println!("Found error: {:?}", error_entry);
        
        // This will explode:
        entries.push(LogEntry {
            timestamp: "NOW",
            status: "INFO",
            ip_address: "127.0.0.1",
            http_route: "/",
            status_code: 200,
            message: "Analysis Complete"
        });
    }
    
}

// =================================================================================
// Exercise 5: The Custom Iterator (Manual Lifetime Management)
// =================================================================================
// Goal: Implement `Iterator` manually for a struct holding a reference.
//
// Challenge:
// 1. We have a struct `LogIterator` that holds a reference to a slice of entries.
// 2. Implement the `Iterator` trait for it.
// 3. The `Item` type must be `&'a LogEntry<'a>`.
// 4. You will need to manage the `index` manually.
//
// This forces you to write out the lifetimes in the `impl` block explicitly.
pub struct LogIterator<'a> {
    pub entries: &'a [LogEntry<'a>],
    pub index: usize,
}

impl<'a> Iterator for LogIterator<'a> {
    // TODO: Define the Item type
    type Item = (); // Change this to &'a LogEntry<'a>

    fn next(&mut self) -> Option<Self::Item> {
        // TODO: Implement the logic to return the next item
        None
    }
}
