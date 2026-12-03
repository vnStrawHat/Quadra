//! The orders and the messages of the dashboard, and how its elements are counted.
//!
//! From gui-bench (github.com/zortax/gui-bench, `apps/shared/dashboard.rs` at commit `09e4a1f`,
//! Apache-2.0), the spec every app of that benchmark draws from. Changed here: the one file
//! is split in four to keep to this repository's file size and formatted as its files are, and its
//! tests are left out.

#![allow(dead_code)]

use super::*;

/// The status of an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    Paid,
    Refunded,
    Shipped,
    Pending,
}

impl Status {
    /// Every status in the order of the filter checkboxes.
    pub const ALL: [Status; 4] = [Status::Paid, Status::Pending, Status::Shipped, Status::Refunded];

    /// Returns the text of the pill and of the checkbox.
    pub fn label(self) -> &'static str {
        match self {
            Status::Paid => "Paid",
            Status::Refunded => "Refunded",
            Status::Shipped => "Shipped",
            Status::Pending => "Pending",
        }
    }

    /// Returns the pill background and text colors.
    pub fn colors(self) -> (u32, u32) {
        match self {
            Status::Paid => (0xdcfce7, 0x166534),
            Status::Refunded => (0xfee2e2, 0x991b1b),
            Status::Shipped => (0xdbeafe, 0x1e40af),
            Status::Pending => (0xfef3c7, 0x92400e),
        }
    }

    /// Returns the index of the status in `ALL`, which is its checkbox row.
    pub fn filter_row(self) -> usize {
        Status::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// The first names of the customers and authors.
pub const FIRST_NAMES: [&str; 16] = [
    "Olivia", "Liam", "Emma", "Noah", "Ava", "Elias", "Mia", "Lucas", "Sofia", "Mateo", "Clara", "Jonas",
    "Lea", "Felix", "Hanna", "Theo",
];
/// The last names of the customers and authors.
pub const LAST_NAMES: [&str; 13] = [
    "Schmidt", "Garcia", "Nguyen", "Okafor", "Rossi", "Kowalski", "Silva", "Tanaka", "Dubois", "Moreau",
    "Larsen", "Novak", "Petrov",
];

/// One order of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    /// The order number, shown as `#<number>`.
    pub number: u32,
    pub customer: String,
    /// The two initials of the customer.
    pub initials: String,
    pub avatar: u32,
    pub status: Status,
    /// The progress in percent, 0..=100.
    pub progress: u32,
    /// The amount in cents.
    pub cents: u64,
}

impl Order {
    /// Returns the amount as `$1,234.56`.
    pub fn amount(&self) -> String {
        format!("${}.{:02}", thousands(self.cents / 100), self.cents % 100)
    }

    /// Returns the order number as `#10200`.
    pub fn number_text(&self) -> String {
        format!("#{}", self.number)
    }
}

/// Returns order `i` of the table. Order 1 is refunded, so hiding refunded orders moves the rows
/// from row 1 on.
pub fn order(i: usize) -> Order {
    let first = FIRST_NAMES[(i * 7) % FIRST_NAMES.len()];
    let last = LAST_NAMES[(i * 5 + i / 3) % LAST_NAMES.len()];
    let status = [Status::Paid, Status::Refunded, Status::Shipped, Status::Pending][i % 4];
    Order {
        number: 10200 + i as u32,
        customer: format!("{first} {last}"),
        initials: format!("{}{}", &first[..1], &last[..1]),
        avatar: AVATAR_COLORS[(i * 5) % AVATAR_COLORS.len()],
        status,
        progress: ((i * 37) % 101) as u32,
        cents: cents(i),
    }
}

/// Returns the amount of order `i` in cents.
pub fn cents(i: usize) -> u64 {
    ((i as u64 * 7919) % 500_000) + 1_000
}

/// Returns the indices of the orders of the list in the order of its rows: by amount, largest
/// first, when `sorted`, and `0..count` otherwise. Orders with the same amount keep their order.
pub fn list_order(count: usize, sorted: bool) -> Vec<u32> {
    let mut indices: Vec<u32> = (0..count as u32).collect();
    if sorted {
        indices.sort_by_key(|i| std::cmp::Reverse(cents(*i as usize)));
    }
    indices
}

/// Returns the orders of a table of `count` rows.
pub fn orders(count: usize) -> Vec<Order> {
    (0..count).map(order).collect()
}

/// Returns true when an order passes the status filter (`shown[k]` for `Status::ALL[k]`) and the
/// search text, which matches the customer name without regard to case.
pub fn visible(order: &Order, shown: &[bool; 4], search: &str) -> bool {
    shown[order.status.filter_row()]
        && (search.is_empty() || order.customer.to_lowercase().contains(&search.to_lowercase()))
}

/// Returns the orders in the order the table shows them: by amount, largest first, when
/// `sorted`, and as given otherwise. Orders with the same amount keep their order.
pub fn arranged(mut orders: Vec<Order>, sorted: bool) -> Vec<Order> {
    if sorted {
        orders.sort_by(|a, b| b.cents.cmp(&a.cents));
    }
    orders
}

/// The sentences of the message bodies.
pub const SENTENCES: [&str; 12] = [
    "The export for last quarter is ready and I attached the summary to the ticket.",
    "Could you take another look at the numbers for the northern region before the call?",
    "We shipped the fix this morning.",
    "Refunds are up a little this week, mostly from one campaign that ran with the wrong price.",
    "Thanks, that works for me.",
    "I moved the review to Thursday so that everyone from the warehouse team can join us.",
    "The new dashboard loads much faster on the old laptops, which the support team noticed at once.",
    "Please confirm the address.",
    "Two orders are still waiting for the customs papers and should go out early next week.",
    "Let me know if anything is missing.",
    "Conversion went down after the redesign of the checkout, so we are testing the old layout again.",
    "Great work on the launch!",
];

/// One message of the feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub author: String,
    /// The two initials of the author.
    pub initials: String,
    pub avatar: u32,
    /// The time, such as `09:41`.
    pub time: String,
    /// One to three sentences.
    pub body: String,
}

/// Returns message `i` of the feed.
pub fn message(i: usize) -> Message {
    let first = FIRST_NAMES[(i * 3 + 1) % FIRST_NAMES.len()];
    let last = LAST_NAMES[(i * 7 + 2) % LAST_NAMES.len()];
    let body =
        (0..=i % 3).map(|k| SENTENCES[(i * 5 + k * 7) % SENTENCES.len()]).collect::<Vec<_>>().join(" ");
    Message {
        author: format!("{first} {last}"),
        initials: format!("{}{}", &first[..1], &last[..1]),
        avatar: AVATAR_COLORS[(i * 3) % AVATAR_COLORS.len()],
        time: format!("{:02}:{:02}", 8 + (i / 6) % 10, (i * 7) % 60),
        body,
    }
}

/// Returns the messages of a feed of `count` cards.
pub fn messages(count: usize) -> Vec<Message> {
    (0..count).map(message).collect()
}

/// The number of elements the overview holds with `count` orders, and the messages page with
/// `count` messages, as the spec counts them: one per box, text, control and bar. Frameworks
/// build more or fewer nodes of their own; results use this count as the size of the app.
pub fn elements(count: usize) -> usize {
    CHROME_ELEMENTS + ORDER_ELEMENTS * count
}

/// The elements outside the orders: the sidebar (39), the top bar (8), the metric cards (69), the
/// chart card (84), the filter card (21), and the orders card with its header (7).
pub const CHROME_ELEMENTS: usize = 228;
/// The elements of one order row: the row, five cells, the avatar, the name, the pill, the track
/// and its fill.
pub const ORDER_ELEMENTS: usize = 11;
