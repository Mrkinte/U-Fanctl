const ATTRIBUTE_COUNT: usize = 30;
const ATTRIBUTE_SIZE: usize = 12;
const ATTRIBUTE_START: usize = 2;
const RAW_OFFSET: usize = 5;
const MAX_PLAUSIBLE: f64 = 150.0;

const ATTRIBUTE_TEMPERATURE: u8 = 194;
const ATTRIBUTE_AIRFLOW: u8 = 190;

pub fn parse_ata_temperature(data: &[u8; 512]) -> Option<f64> {
    temperature_attribute(data, ATTRIBUTE_TEMPERATURE)
        .or_else(|| temperature_attribute(data, ATTRIBUTE_AIRFLOW))
}

fn temperature_attribute(data: &[u8; 512], id: u8) -> Option<f64> {
    for index in 0..ATTRIBUTE_COUNT {
        let offset = ATTRIBUTE_START + index * ATTRIBUTE_SIZE;

        if data[offset] != id {
            continue;
        }

        let raw = read_raw(data, offset + RAW_OFFSET)?;

        if raw <= MAX_PLAUSIBLE as u64 {
            return Some(raw as f64);
        }

        // 部分 ATA 盘把温度与最小/最大值打包在同一整数里，低字节才是当前温度
        let low_byte = (raw & 0xFF) as f64;

        if low_byte <= MAX_PLAUSIBLE {
            return Some(low_byte);
        }

        return None;
    }

    None
}

fn read_raw(data: &[u8; 512], offset: usize) -> Option<u64> {
    let bytes = data.get(offset..offset + 6)?;

    let raw = bytes.iter().enumerate().fold(0u64, |value, (index, byte)| {
        value | (u64::from(*byte) << (8 * index))
    });

    Some(raw)
}
