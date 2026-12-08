use u_fanctl::domain::fan::{byte_to_percent, percent_to_byte};

#[test]
fn converts_percent_to_byte() {
    assert_eq!(percent_to_byte(5), 13);
    assert_eq!(percent_to_byte(50), 128);
    assert_eq!(percent_to_byte(100), 255);
    assert_eq!(percent_to_byte(0), 13);
    assert_eq!(percent_to_byte(200), 255);
}

#[test]
fn converts_byte_to_percent() {
    assert_eq!(byte_to_percent(0), 0);
    assert_eq!(byte_to_percent(128), 50);
    assert_eq!(byte_to_percent(255), 100);
}
