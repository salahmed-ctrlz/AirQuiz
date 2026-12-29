//! The first sheet of a workbook. Cells are streamed rather than loaded as a
//! grid, so one stray cell far down the sheet cannot exhaust memory.

use std::collections::BTreeMap;
use std::io::Cursor;

use calamine::{Data, DataRef, Reader, Xlsx};

use crate::formats::sink::Sink;
use crate::formats::{FormatError, archive};
use crate::model::Quiz;

const MAX_ROWS: usize = 5_000;
const MAX_COLUMNS: u32 = 64;

pub(in crate::formats) fn read(bytes: &[u8], title: &str, sink: &mut Sink) -> Result<Quiz, FormatError> {
    archive::check_expanded_size(bytes)?;
    let malformed = |e: calamine::XlsxError| FormatError::Malformed(e.to_string());
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(malformed)?;
    let sheet = book.sheet_names().first().cloned().ok_or(FormatError::Empty)?;
    let mut cells = book.worksheet_cells_reader(&sheet).map_err(malformed)?;

    let mut rows: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    while let Some(cell) = cells.next_cell().map_err(malformed)? {
        let (row, column) = cell.get_position();
        let text = cell_text(cell.get_value());
        if column >= MAX_COLUMNS || text.is_empty() {
            continue;
        }
        if rows.len() >= MAX_ROWS && !rows.contains_key(&row) {
            sink.warn(None, "only the first 5000 rows were read");
            break;
        }
        let cells = rows.entry(row).or_default();
        let column = column as usize;
        if cells.len() <= column {
            cells.resize(column + 1, String::new());
        }
        cells[column] = text;
    }
    super::build(rows.into_values(), title, sink)
}

fn cell_text(value: &DataRef) -> String {
    match Data::from(value.clone()) {
        Data::Empty | Data::Error(_) => String::new(),
        other => other.to_string(),
    }
}
