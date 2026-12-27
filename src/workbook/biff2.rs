//! Reads numbers from Excel 2 files (BIFF2). Some measuring programs still
//! export this format, but calamine only knows `.xls` from Excel 5 on.
//!
//! The file is a plain sequence of records: type (`u16`), length (`u16`),
//! data; everything little-endian. It holds exactly one sheet.

use calamine::{Cell, CellLimitExceeded, Data, Range};
use thiserror::Error;

/// Start of the file: a BOF record of BIFF2 with its length.
const SIGNATURE: [u8; 4] = [0x09, 0x00, 0x04, 0x00];
const HEADER_LENGTH: usize = 4;

mod record {
    pub const INTEGER: u16 = 0x0002;
    pub const NUMBER: u16 = 0x0003;
    pub const FORMULA: u16 = 0x0006;
    pub const END: u16 = 0x000A;
}

/// Cell records: row, column and three bytes of attributes before the value.
const ROW_OFFSET: usize = 0;
const COLUMN_OFFSET: usize = 2;
const VALUE_OFFSET: usize = 7;
/// A formula result ending like this is a text, truth value or error.
const NO_NUMBER_MARK: [u8; 2] = [0xFF, 0xFF];

#[derive(Debug, Error)]
pub enum Biff2Error {
    #[error("the Excel 2 file is damaged or incomplete at byte {position}")]
    Damaged { position: usize },
    #[error("the Excel 2 file is too large: {0}")]
    TooLarge(#[from] CellLimitExceeded),
}

pub fn is_biff2(content: &[u8]) -> bool {
    content.starts_with(&SIGNATURE)
}

/// All cells with a number, at their position in the sheet.
pub fn read_numbers(content: &[u8]) -> Result<Range<Data>, Biff2Error> {
    let mut cells = Vec::new();
    let mut position = 0;
    loop {
        let damaged = || Biff2Error::Damaged { position };
        let (kind, data) = record_at(content, position).ok_or_else(damaged)?;
        match kind {
            record::END => break,
            record::INTEGER | record::NUMBER | record::FORMULA => {
                cells.extend(number_cell(kind, data).ok_or_else(damaged)?);
            }
            _ => {}
        }
        position += HEADER_LENGTH + data.len();
    }
    // `from_sparse` expects the cells ordered by row.
    cells.sort_by_key(Cell::get_position);
    Ok(Range::from_sparse(cells)?)
}

fn record_at(content: &[u8], position: usize) -> Option<(u16, &[u8])> {
    let kind = u16::from_le_bytes(bytes(content, position)?);
    let length = u16::from_le_bytes(bytes(content, position + 2)?);
    let start = position + HEADER_LENGTH;
    let data = content.get(start..start + usize::from(length))?;
    Some((kind, data))
}

/// `None` if the record is too short, `Some(None)` for a formula without a
/// number as result.
fn number_cell(kind: u16, data: &[u8]) -> Option<Option<Cell<Data>>> {
    let row = u16::from_le_bytes(bytes(data, ROW_OFFSET)?);
    let column = u16::from_le_bytes(bytes(data, COLUMN_OFFSET)?);
    let value = if kind == record::INTEGER {
        f64::from(u16::from_le_bytes(bytes(data, VALUE_OFFSET)?))
    } else {
        let value: [u8; 8] = bytes(data, VALUE_OFFSET)?;
        if kind == record::FORMULA && value.ends_with(&NO_NUMBER_MARK) {
            return Some(None);
        }
        f64::from_le_bytes(value)
    };
    let position = (u32::from(row), u32::from(column));
    Some(Some(Cell::new(position, Data::Float(value))))
}

fn bytes<const N: usize>(data: &[u8], offset: usize) -> Option<[u8; N]> {
    data.get(offset..offset + N)?.try_into().ok()
}

#[cfg(test)]
#[path = "../tests/biff2.rs"]
mod tests;
