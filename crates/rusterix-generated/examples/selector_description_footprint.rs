use std::collections::BTreeSet;

use rusterix_generated::registry::REGISTRY;

fn main() {
    let mut item_entries = 0usize;
    let mut item_bytes = 0usize;
    let mut item_non_empty_entries = 0usize;
    let mut item_non_empty_bytes = 0usize;
    let mut item_unique_non_empty = BTreeSet::<&'static str>::new();

    let mut entry_entries = 0usize;
    let mut entry_bytes = 0usize;
    let mut entry_non_empty_entries = 0usize;
    let mut entry_non_empty_bytes = 0usize;
    let mut entry_unique_non_empty = BTreeSet::<&'static str>::new();

    for descriptor in REGISTRY.descriptors {
        for description in descriptor.selector_item_descriptions {
            item_entries += 1;
            item_bytes += description.len();
            if !description.trim().is_empty() {
                item_non_empty_entries += 1;
                item_non_empty_bytes += description.len();
                item_unique_non_empty.insert(description);
            }
        }
        for description in descriptor.selector_entry_descriptions {
            entry_entries += 1;
            entry_bytes += description.len();
            if !description.trim().is_empty() {
                entry_non_empty_entries += 1;
                entry_non_empty_bytes += description.len();
                entry_unique_non_empty.insert(description);
            }
        }
    }

    let item_unique_non_empty_bytes = item_unique_non_empty
        .iter()
        .map(|text| text.len())
        .sum::<usize>();
    let entry_unique_non_empty_bytes = entry_unique_non_empty
        .iter()
        .map(|text| text.len())
        .sum::<usize>();

    println!("descriptors={}", REGISTRY.descriptors.len());
    println!("selector_item_description_entries={item_entries}");
    println!("selector_item_description_bytes={item_bytes}");
    println!("selector_item_description_non_empty_entries={item_non_empty_entries}");
    println!("selector_item_description_non_empty_bytes={item_non_empty_bytes}");
    println!(
        "selector_item_description_unique_non_empty_entries={}",
        item_unique_non_empty.len()
    );
    println!("selector_item_description_unique_non_empty_bytes={item_unique_non_empty_bytes}");
    println!("selector_entry_description_entries={entry_entries}");
    println!("selector_entry_description_bytes={entry_bytes}");
    println!("selector_entry_description_non_empty_entries={entry_non_empty_entries}");
    println!("selector_entry_description_non_empty_bytes={entry_non_empty_bytes}");
    println!(
        "selector_entry_description_unique_non_empty_entries={}",
        entry_unique_non_empty.len()
    );
    println!("selector_entry_description_unique_non_empty_bytes={entry_unique_non_empty_bytes}");
    println!(
        "selector_description_non_empty_bytes_total={}",
        item_non_empty_bytes + entry_non_empty_bytes
    );
}
