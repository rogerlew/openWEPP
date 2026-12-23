use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::sync::Arc;

use arrow_array::{
    Array, ArrayRef, Date32Array, Float64Array, Int32Array, RecordBatch, StringArray,
};
use arrow_ipc::{reader::FileReader, writer::FileWriter};
use arrow_schema::{DataType, Field, Schema};
use parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};
use parquet::basic::{BrotliLevel, Compression, GzipLevel, ZstdLevel};
use parquet::file::properties::WriterProperties;
use parquet::file::reader::{FileReader as ParquetFileReader, SerializedFileReader};

fn schema_and_batch() -> (Arc<Schema>, RecordBatch) {
    let mut dataset_metadata = HashMap::new();
    dataset_metadata.insert("dataset_version".to_owned(), "1.4".to_owned());
    let mut depth_metadata = HashMap::new();
    depth_metadata.insert("units".to_owned(), "mm".to_owned());
    depth_metadata.insert("precision".to_owned(), "f64".to_owned());
    let schema = Arc::new(Schema::new_with_metadata(
        vec![
            Field::new("sequence", DataType::Int32, false),
            Field::new("date", DataType::Date32, true),
            Field::new("depth_mm", DataType::Float64, true).with_metadata(depth_metadata),
            Field::new("label", DataType::Utf8, true),
        ],
        dataset_metadata,
    ));
    let batch = RecordBatch::try_new(
        Arc::clone(&schema),
        vec![
            Arc::new(Int32Array::from(vec![10, 20, 30])) as ArrayRef,
            Arc::new(Date32Array::from(vec![Some(19_723), None, Some(19_725)])),
            Arc::new(Float64Array::from(vec![
                Some(0.123_456_789_012_345),
                None,
                Some(-17.25),
            ])),
            Arc::new(StringArray::from(vec![Some("first"), None, Some("third")])),
        ],
    )
    .expect("fixture batch");
    (schema, batch)
}

fn assert_batch(batch: &RecordBatch) {
    assert_eq!(
        batch
            .schema_ref()
            .fields()
            .iter()
            .map(|field| field.name())
            .collect::<Vec<_>>(),
        ["sequence", "date", "depth_mm", "label"]
    );
    for (index, (data_type, nullable)) in [
        (DataType::Int32, false),
        (DataType::Date32, true),
        (DataType::Float64, true),
        (DataType::Utf8, true),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(batch.schema_ref().field(index).data_type(), &data_type);
        assert_eq!(batch.schema_ref().field(index).is_nullable(), nullable);
    }
    assert_eq!(
        batch.schema_ref().field(2).metadata().get("units"),
        Some(&"mm".to_owned())
    );
    assert_eq!(
        batch.schema_ref().field(2).metadata().get("precision"),
        Some(&"f64".to_owned())
    );
    let sequence = batch
        .column(0)
        .as_any()
        .downcast_ref::<Int32Array>()
        .expect("sequence type");
    assert_eq!(sequence.values(), &[10, 20, 30]);
    assert_eq!(sequence.null_count(), 0);
    let date = batch
        .column(1)
        .as_any()
        .downcast_ref::<Date32Array>()
        .expect("date type");
    assert_eq!(date.value(0), 19_723);
    assert!(date.is_null(1));
    assert_eq!(date.value(2), 19_725);
    assert_eq!(date.null_count(), 1);
    assert!(!date.is_null(0));
    assert!(!date.is_null(2));
    let depth = batch
        .column(2)
        .as_any()
        .downcast_ref::<Float64Array>()
        .expect("depth type");
    assert_eq!(
        depth.value(0).to_bits(),
        0.123_456_789_012_345_f64.to_bits()
    );
    assert!(depth.is_null(1));
    assert_eq!(depth.value(2).to_bits(), (-17.25_f64).to_bits());
    assert_eq!(depth.null_count(), 1);
    assert!(!depth.is_null(0));
    assert!(!depth.is_null(2));
    let label = batch
        .column(3)
        .as_any()
        .downcast_ref::<StringArray>()
        .expect("label type");
    assert_eq!(label.value(0), "first");
    assert!(label.is_null(1));
    assert_eq!(label.value(2), "third");
    assert_eq!(label.null_count(), 1);
    assert!(!label.is_null(0));
    assert!(!label.is_null(2));
}

fn assert_parquet_compression(path: &std::path::Path, expected: Compression) {
    let reader = SerializedFileReader::new(File::open(path).expect("Parquet metadata input"))
        .expect("Parquet metadata reader");
    assert!(reader.metadata().num_row_groups() > 0);
    for row_group_index in 0..reader.metadata().num_row_groups() {
        let row_group = reader.metadata().row_group(row_group_index);
        assert!(row_group.num_columns() > 0);
        for column_index in 0..row_group.num_columns() {
            assert_eq!(row_group.column(column_index).compression(), expected);
        }
    }
}

fn legacy_fixture_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/dependency_compatibility")
        .join(name)
}

#[test]
fn arrow54_ipc_and_parquet_fixtures_remain_readable() {
    let mut ipc = FileReader::try_new(
        File::open(legacy_fixture_path("arrow54.ipc")).expect("legacy IPC fixture"),
        None,
    )
    .expect("Arrow 59 should read the frozen Arrow 54 IPC fixture");
    assert_batch(
        &ipc.next()
            .expect("legacy IPC batch")
            .expect("valid legacy IPC batch"),
    );
    assert_eq!(
        ipc.schema().metadata().get("dataset_version"),
        Some(&"1.4".to_owned()),
        "legacy IPC dataset metadata"
    );
    assert!(ipc.next().is_none());

    for (name, compression) in [
        ("arrow54-snappy.parquet", Compression::SNAPPY),
        (
            "arrow54-zstd.parquet",
            Compression::ZSTD(ZstdLevel::default()),
        ),
        ("arrow54-uncompressed.parquet", Compression::UNCOMPRESSED),
    ] {
        let fixture = legacy_fixture_path(name);
        assert_parquet_compression(&fixture, compression);
        let reader = ParquetRecordBatchReaderBuilder::try_new(
            File::open(fixture).expect("legacy Parquet fixture"),
        )
        .expect("Arrow 59 should read the frozen Arrow 54 Parquet fixture");
        assert_eq!(
            reader.schema().metadata().get("dataset_version"),
            Some(&"1.4".to_owned()),
            "{name} dataset metadata"
        );
        let batches = reader
            .build()
            .expect("legacy Parquet batch reader")
            .collect::<Result<Vec<_>, _>>()
            .expect("legacy Parquet batches");
        assert_eq!(batches.len(), 1, "{name}");
        assert_batch(&batches[0]);
    }
}

#[test]
fn parquet_and_ipc_roundtrip_retained_codecs_and_refuse_malformed_inputs() {
    let temp = std::env::temp_dir().join(format!(
        "openwepp-dependency-parquet-codec-{}",
        std::process::id()
    ));
    fs::create_dir_all(&temp).expect("temporary directory");
    let (schema, batch) = schema_and_batch();
    let ipc_path = temp.join("candidate.ipc");
    let mut ipc = FileWriter::try_new(File::create(&ipc_path).expect("IPC output"), &schema)
        .expect("IPC writer");
    ipc.write(&batch).expect("IPC write");
    ipc.finish().expect("IPC finish");
    let mut ipc_reader =
        FileReader::try_new(File::open(&ipc_path).expect("IPC input"), None).expect("IPC reader");
    assert_batch(
        &ipc_reader
            .next()
            .expect("IPC batch")
            .expect("valid IPC batch"),
    );
    assert_eq!(
        ipc_reader.schema().metadata().get("dataset_version"),
        Some(&"1.4".to_owned()),
        "candidate IPC dataset metadata"
    );
    assert!(ipc_reader.next().is_none());

    for (name, compression) in [
        ("snappy", Compression::SNAPPY),
        ("zstd", Compression::ZSTD(ZstdLevel::default())),
        ("gzip", Compression::GZIP(GzipLevel::default())),
        ("brotli", Compression::BROTLI(BrotliLevel::default())),
        ("lz4", Compression::LZ4),
        ("lz4-raw", Compression::LZ4_RAW),
        ("uncompressed", Compression::UNCOMPRESSED),
    ] {
        let path = temp.join(format!("{name}.parquet"));
        let props = WriterProperties::builder()
            .set_compression(compression)
            .build();
        let mut writer = ArrowWriter::try_new(
            File::create(&path).expect("Parquet output"),
            Arc::clone(&schema),
            Some(props),
        )
        .expect("Parquet writer");
        writer.write(&batch).expect("Parquet write");
        writer.close().expect("Parquet finish");
        assert_parquet_compression(&path, compression);
        let reader =
            ParquetRecordBatchReaderBuilder::try_new(File::open(&path).expect("Parquet input"))
                .expect("Parquet reader");
        assert_eq!(
            reader.schema().metadata().get("dataset_version"),
            Some(&"1.4".to_owned()),
            "{name} dataset metadata"
        );
        let batches = reader
            .build()
            .expect("Parquet batch reader")
            .collect::<Result<Vec<_>, _>>()
            .expect("Parquet batches");
        assert_eq!(batches.len(), 1, "{name}");
        assert_batch(&batches[0]);
    }

    let malformed = temp.join("malformed.parquet");
    File::create(&malformed)
        .expect("malformed output")
        .write_all(b"not parquet")
        .expect("malformed bytes");
    assert!(
        ParquetRecordBatchReaderBuilder::try_new(File::open(malformed).expect("malformed input"))
            .is_err()
    );
    let malformed_ipc = temp.join("malformed.ipc");
    File::create(&malformed_ipc)
        .expect("malformed IPC output")
        .write_all(b"not arrow ipc")
        .expect("malformed IPC bytes");
    assert!(
        FileReader::try_new(
            File::open(malformed_ipc).expect("malformed IPC input"),
            None
        )
        .is_err()
    );
    fs::remove_dir_all(temp).expect("temporary output cleanup");
}
