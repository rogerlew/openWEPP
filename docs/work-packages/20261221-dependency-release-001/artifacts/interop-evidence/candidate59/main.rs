use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use arrow_array::{Array, ArrayRef, Date32Array, Float64Array, Int32Array, RecordBatch, StringArray};
use arrow_ipc::{reader::FileReader, writer::FileWriter};
use arrow_schema::{DataType, Field, Schema};
use parquet::arrow::{ArrowWriter, arrow_reader::ParquetRecordBatchReaderBuilder};
use parquet::basic::Compression;
use parquet::file::properties::WriterProperties;

fn assert_schema(schema: &Schema) {
    assert_eq!(schema.metadata().get("dataset_version"), Some(&"1.4".to_owned()));
    assert_eq!(schema.fields().len(), 4);
    assert_eq!(schema.field(0).name(), "sequence");
    assert_eq!(schema.field(0).data_type(), &DataType::Int32);
    assert!(!schema.field(0).is_nullable());
    assert_eq!(schema.field(1).name(), "date");
    assert_eq!(schema.field(1).data_type(), &DataType::Date32);
    assert!(schema.field(1).is_nullable());
    assert_eq!(schema.field(2).name(), "depth_mm");
    assert_eq!(schema.field(2).metadata().get("units"), Some(&"mm".to_owned()));
    assert_eq!(schema.field(3).name(), "label");
}

fn assert_batch(batch: &RecordBatch) {
    assert_eq!(batch.num_rows(), 3);
    assert_eq!(batch.column(0).as_any().downcast_ref::<Int32Array>().unwrap().values(), &[10, 20, 30]);
    assert_eq!(batch.column(1).as_any().downcast_ref::<Date32Array>().unwrap().value(0), 19_723);
    assert!(batch.column(1).is_null(1));
    let depth = batch.column(2).as_any().downcast_ref::<Float64Array>().unwrap();
    assert_eq!(depth.value(0).to_bits(), 0.123_456_789_012_345_f64.to_bits());
    assert!(depth.is_null(1));
    assert_eq!(depth.value(2), -17.25);
    let label = batch.column(3).as_any().downcast_ref::<StringArray>().unwrap();
    assert_eq!(label.value(0), "first");
    assert!(label.is_null(1));
    assert_eq!(label.value(2), "third");
}

fn read_old(input: &Path) {
    let file = File::open(input.join("arrow54.ipc")).unwrap();
    let mut reader = FileReader::try_new(file, None).unwrap();
    let batch = reader.next().unwrap().unwrap();
    assert_schema(batch.schema_ref());
    assert_batch(&batch);
    assert!(reader.next().is_none());
    for name in ["arrow54-snappy.parquet", "arrow54-zstd.parquet", "arrow54-uncompressed.parquet"] {
        let builder = ParquetRecordBatchReaderBuilder::try_new(File::open(input.join(name)).unwrap()).unwrap();
        assert_schema(builder.schema());
        let batches = builder.build().unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(batches.len(), 1);
        assert_batch(&batches[0]);
    }
    let malformed = input.join("malformed.parquet");
    File::create(&malformed).unwrap().write_all(b"not parquet").unwrap();
    assert!(ParquetRecordBatchReaderBuilder::try_new(File::open(malformed).unwrap()).is_err());
    let malformed_ipc = input.join("malformed.ipc");
    File::create(&malformed_ipc).unwrap().write_all(b"not arrow ipc").unwrap();
    assert!(FileReader::try_new(File::open(malformed_ipc).unwrap(), None).is_err());
}

fn write_candidate(output: &Path) {
    fs::create_dir_all(output).unwrap();
    let mut metadata = HashMap::new();
    metadata.insert("dataset_version".to_owned(), "1.4".to_owned());
    metadata.insert("producer".to_owned(), "arrow59-candidate".to_owned());
    let mut depth = HashMap::new(); depth.insert("units".to_owned(), "mm".to_owned()); depth.insert("precision".to_owned(), "f64".to_owned());
    let schema = Arc::new(Schema::new_with_metadata(vec![Field::new("sequence", DataType::Int32, false), Field::new("date", DataType::Date32, true), Field::new("depth_mm", DataType::Float64, true).with_metadata(depth), Field::new("label", DataType::Utf8, true)], metadata));
    let batch = RecordBatch::try_new(Arc::clone(&schema), vec![Arc::new(Int32Array::from(vec![10,20,30])) as ArrayRef, Arc::new(Date32Array::from(vec![Some(19_723),None,Some(19_725)])), Arc::new(Float64Array::from(vec![Some(0.123_456_789_012_345),None,Some(-17.25)])), Arc::new(StringArray::from(vec![Some("first"),None,Some("third")]))]).unwrap();
    let mut ipc = FileWriter::try_new(File::create(output.join("arrow59.ipc")).unwrap(), &schema).unwrap(); ipc.write(&batch).unwrap(); ipc.finish().unwrap();
    for (name, compression) in [
        ("arrow59-snappy.parquet", Compression::SNAPPY),
        ("arrow59-zstd.parquet", Compression::ZSTD(Default::default())),
        ("arrow59-gzip.parquet", Compression::GZIP(Default::default())),
        ("arrow59-brotli.parquet", Compression::BROTLI(Default::default())),
        ("arrow59-lz4.parquet", Compression::LZ4),
        ("arrow59-lz4-raw.parquet", Compression::LZ4_RAW),
        ("arrow59-uncompressed.parquet", Compression::UNCOMPRESSED),
    ] {
        let props = WriterProperties::builder().set_compression(compression).build();
        let mut writer = ArrowWriter::try_new(File::create(output.join(name)).unwrap(), Arc::clone(&schema), Some(props)).unwrap(); writer.write(&batch).unwrap(); writer.close().unwrap();
    }
}

fn main() { let root=Path::new("/tmp/owdep-old54/fixtures"); read_old(root); write_candidate(Path::new("/tmp/owdep-candidate59/fixtures")); }
