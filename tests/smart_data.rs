use u_fanctl::hardware::disk_nvme;
use u_fanctl::hardware::smart_data;

fn set_attribute(data: &mut [u8; 512], index: usize, id: u8, raw: u64) {
    let offset = 2 + index * 12;
    data[offset] = id;

    for index in 0..6 {
        data[offset + 5 + index] = ((raw >> (8 * index)) & 0xFF) as u8;
    }
}

#[test]
fn parses_attribute_194() {
    let mut data = [0u8; 512];
    set_attribute(&mut data, 0, 194, 35);

    assert_eq!(smart_data::parse_ata_temperature(&data), Some(35.0));
}

#[test]
fn parses_packed_attribute_low_byte() {
    let mut data = [0u8; 512];
    set_attribute(&mut data, 0, 194, 7718);

    assert_eq!(smart_data::parse_ata_temperature(&data), Some(38.0));
}

#[test]
fn falls_back_to_attribute_190() {
    let mut data = [0u8; 512];
    set_attribute(&mut data, 0, 190, 41);

    assert_eq!(smart_data::parse_ata_temperature(&data), Some(41.0));
}

#[test]
fn returns_none_without_temperature_attribute() {
    let data = [0u8; 512];

    assert_eq!(smart_data::parse_ata_temperature(&data), None);
}

#[test]
fn parses_nvme_temperature() {
    let mut buffer = [0u8; 3];
    let kelvin: u16 = 311;
    buffer[1..3].copy_from_slice(&kelvin.to_le_bytes());

    assert_eq!(disk_nvme::parse_temperature(&buffer), Some(38.0));
}

#[test]
fn rejects_invalid_nvme_temperature() {
    let buffer = [0u8; 3];

    assert_eq!(disk_nvme::parse_temperature(&buffer), None);
}
