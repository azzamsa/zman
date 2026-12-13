pub mod cli;
pub mod error;
pub mod output;
pub mod progress;

pub use error::Error;

/// Today's date in the system time zone.
pub fn today() -> jiff::civil::Date {
    jiff::ZonedDateTime::now().date()
}
