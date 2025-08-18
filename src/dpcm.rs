// DPCM decoding with 0x87 mid-bias and absolute 12-bit refresh codes

// TODO this works for YYYY but BGGR may have a slightly different packing

const MID: u8 = 0x87;

pub fn unpack(payload: &[u8], n: Option<usize>) -> Vec<u16> {
    let mut decoded = Vec::with_capacity(n.unwrap_or(0));
    let mut last = 0;
    let mut zero = false;
    for &byte in payload {
        if zero {
            zero = false;
            last |= byte as u16;
            decoded.push(last << 4)
        } else if byte & 0xF0 == 0 {
            zero = true;
            last = (byte as u16) << 8;
        } else {
            if byte > MID {
                last = last.saturating_add((byte - MID) as u16);
            } else {
                last = last.saturating_sub((MID - byte) as u16);
            }
            decoded.push(last << 4)
        }
    }

    decoded
}
