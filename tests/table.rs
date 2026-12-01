//! Fixture replays and format properties of the borrowing table reader.
mod common;

use ricemath_verify::Error;
use ricemath_verify::table::parse_table;
#[cfg(feature = "std")]
use ricemath_verify::table::read_file;

#[test]
fn parse_table_replays_every_row() {
    let report = common::replay_exact("parse_table", "-", |args| {
        let text = common::unescape(args);
        let table = parse_table(&text)?;
        let mut records = table.records();
        let (lines, first) = records.next().map_or_else(
            || ("-".to_string(), "-".to_string()),
            |first| {
                let last = records.last().unwrap_or(first);
                let fields: Vec<_> = (0..table.column_count())
                    .filter_map(|i| first.field(i))
                    .collect();
                (
                    format!("{},{}", first.line(), last.line()),
                    fields.join("|"),
                )
            },
        );
        Ok(format!(
            "columns={};header={};records={};lines={lines};first={first}",
            table.column_count(),
            table.header_lines(),
            table.record_count()
        ))
    });
    assert_eq!(report.counts(), (20, 11, 0));
}

#[cfg(feature = "std")]
#[test]
fn read_file_replays_every_row() {
    let report = common::replay_exact("read_file", "-", |args| {
        let text = read_file(&common::repo_path(args))?;
        Ok(format!(
            "bytes={};lines={}",
            text.len(),
            text.matches('\n').count()
        ))
    });
    assert_eq!(report.counts(), (4, 2, 0));
}

#[cfg(feature = "std")]
#[test]
fn fixture_record_counts_match_manifest() -> Result<(), Box<dyn core::error::Error>> {
    let manifest = include_str!("fixtures/MANIFEST");
    let mut tables = 0;
    for line in manifest.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.split_whitespace();
        let (_, Some(count), Some(path)) = (fields.next(), fields.next(), fields.next()) else {
            continue;
        };
        if path.starts_with("tests/fixtures/") {
            let text = read_file(&common::repo_path(path))?;
            let table = parse_table(&text)?;
            assert_eq!(table.record_count(), count.parse::<usize>()?, "{path}");
            assert_eq!(table.records().count(), table.record_count());
            tables += 1;
        }
    }
    assert_eq!(tables, 3);
    Ok(())
}

#[cfg(feature = "std")]
#[test]
fn exact_file_records_have_column_width_and_match_helper_count() -> Result<(), Error> {
    let text = read_file(&common::repo_path("tests/fixtures/exact.tsv"))?;
    let table = parse_table(&text)?;
    assert_eq!(table.record_count(), common::exact_rows().len());
    assert_eq!(table.records().count(), table.record_count());
    let mut previous = 0;
    for record in table.records() {
        assert!(record.line() > previous);
        previous = record.line();
        assert_eq!(
            (0..).map_while(|i| record.field(i)).count(),
            table.column_count()
        );
        for i in 0..table.column_count() {
            let name = table.column_name(i).ok_or(Error::Format {
                line: record.line(),
                reason: "missing column",
            })?;
            assert_eq!(table.column(name), Some(i));
            assert_eq!(record.get(&table, name), record.field(i));
        }
        assert_eq!(record.get(&table, "absent"), None);
    }
    assert_eq!(table.column_name(table.column_count()), None);
    Ok(())
}

#[test]
fn crlf_and_lf_preserve_headers_records_and_line_numbers() -> Result<(), Error> {
    let text = "# header\nleft\tright\nalpha\t\n# comment\n\tbeta\n";
    let crlf = text.replace('\n', "\r\n");
    let lf = parse_table(text)?;
    let crlf = parse_table(&crlf)?;
    assert_eq!(
        lf.header().collect::<Vec<_>>(),
        crlf.header().collect::<Vec<_>>()
    );
    assert_eq!(lf.header().count(), lf.header_lines());
    assert_eq!(
        lf.records().collect::<Vec<_>>(),
        crlf.records().collect::<Vec<_>>()
    );
    assert_eq!(lf.records().clone().count(), lf.record_count());
    Ok(())
}

#[test]
fn extra_field_reports_its_physical_line() {
    assert!(matches!(
        parse_table("# header\na\tb\n1\t2\n# comment\n3\t4\t5"),
        Err(Error::Format { line: 5, .. })
    ));
}

#[test]
fn only_one_carriage_return_is_removed_and_unicode_is_preserved() -> Result<(), Error> {
    let table = parse_table("#\r\r\n名\t値\r\n雪\t\r\r\n")?;
    assert_eq!(table.header().next(), Some("#\r"));
    let first = table.records().next();
    assert_eq!(first.and_then(|r| r.get(&table, "名")), Some("雪"));
    assert_eq!(first.and_then(|r| r.field(1)), Some("\r"));
    Ok(())
}
