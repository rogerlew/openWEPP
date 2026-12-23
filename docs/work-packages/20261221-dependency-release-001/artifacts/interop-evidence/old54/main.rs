use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use arrow_array::{ArrayRef, Date32Array, Float64Array, Int32Array, RecordBatch, StringArray};
use arrow_ipc::writer::FileWriter;
use arrow_schema::{DataType, Field, Schema};
use parquet::arrow::ArrowWriter;
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;

fn schema() -> Schema {
    let mut dataset_metadata = HashMap::new();
    dataset_metadata.insert("dataset_version".to_owned(), "1.4".to_owned());
    dataset_metadata.insert("producer".to_owned(), "arrow54-fixture".to_owned());

    let mut depth_metadata = HashMap::new();
    depth_metadata.insert("units".to_owned(), "mm".to_owned());
    depth_metadata.insert("precision".to_owned(), "f64".to_owned());

    Schema::new_with_metadata(
        vec![
            Field::new("sequence", DataType::Int32, false),
            Field::new("date", DataType::Date32, true),
            Field::new("depth_mm", DataType::Float64, true).with_metadata(depth_metadata),
            Field::new("label", DataType::Utf8, true),
        ],
        dataset_metadata,
    )
}

fn batch(schema: Arc<Schema>) -> RecordBatch {
    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(Int32Array::from(vec![10, 20, 30])) as ArrayRef,
            Arc::new(Date32Array::from(vec![Some(19_723), None, Some(19_725)])),
            Arc::new(Float64Array::from(vec![Some(0.123_456_789_012_345), None, Some(-17.25)])),
            Arc::new(StringArray::from(vec![Some("first"), None, Some("third")])),
        ],
    )
    .expect("fixture record batch")
}

fn write_ipc(path: &Path, schema: Arc<Schema>, batch: &RecordBatch) {
    let file = File::create(path).expect("IPC fixture path");
    let mut writer = FileWriter::try_new(file, &schema).expect("IPC writer");
    writer.write(batch).expect("IPC record batch");
    writer.finish().expect("IPC finish");
}

fn write_parquet(path: &Path, schema: Arc<Schema>, batch: &RecordBatch, compression: Compression) {
    let file = File::create(path).expect("Parquet fixture path");
    let properties = WriterProperties::builder().set_compression(compression).build();
    let mut writer = ArrowWriter::try_new(file, schema, Some(properties)).expect("Parquet writer");
    writer.write(batch).expect("Parquet record batch");
    writer.close().expect("Parquet finish");
}

fn main() {
    let output = Path::new("fixtures");
    std::fs::create_dir_all(output).expect("fixture output");
    let schema = Arc::new(schema());
    let batch = batch(Arc::clone(&schema));
    write_ipc(&output.join("arrow54.ipc"), Arc::clone(&schema), &batch);
    write_parquet(&output.join("arrow54-snappy.parquet"), Arc::clone(&schema), &batch, Compression::SNAPPY);
    write_parquet(&output.join("arrow54-zstd.parquet"), Arc::clone(&schema), &batch, Compression::ZSTD(Default::default()));
    write_parquet(&output.join("arrow54-uncompressed.parquet"), schema, &batch, Compression::UNCOMPRESSED);
}
