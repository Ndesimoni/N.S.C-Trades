//! Reading the files.

use super::d;
use crate::history::parse;

#[test]
fn it_reads_the_format_the_downloader_writes() {
    let text =
        "opened_at,open,high,low,close\n2025-03-04 13:00:00,2915.23,2921.10,2912.80,2919.55\n";
    let bars = parse(text).unwrap();
    assert_eq!(bars.len(), 1);
    assert_eq!(bars[0].high, d("2921.10"));
}

#[test]
fn a_file_out_of_order_is_refused_not_sorted() {
    let text = "opened_at,open,high,low,close\n\
                2025-03-04 14:00:00,1,1,1,1\n\
                2025-03-04 13:00:00,1,1,1,1\n";
    assert!(parse(text).is_err());
}
