//! Upstream: doctrine/mongodb-odm tests/Tests/Repository/DefaultGridFSRepositoryTest.php

use crate::php::*;

const FILE: &str = "Documents\\File";
const DATE_TIME: &str = "DateTime";
const UPLOAD_OPTIONS: &str = "Doctrine\\ODM\\MongoDB\\Repository\\UploadOptions";
const OBJECT_ID: &str = "MongoDB\\BSON\\ObjectId";
const USER: &str = "Documents\\User";
const FILE_METADATA: &str = "Documents\\FileMetadata";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const FILE_WITHOUT_METADATA: &str = "Documents\\FileWithoutMetadata";
const FILE_WITHOUT_CHUNK_SIZE: &str = "Documents\\FileWithoutChunkSize";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Repository\\DefaultGridFSRepositoryTest",
    ..TestClass::BASE
};

#[test]
fn testOpenUploadStreamReturnsWritableResource() {
    run(
        &TEST,
        "testOpenUploadStreamReturnsWritableResource",
        |this| {
            let upload_stream =
                getRepository(this, &[])?.call("openUploadStream", args!["somefile.txt"])?;
            assert_is_resource(&upload_stream);

            fwrite(args![upload_stream, "contents"])?;
            fclose(args![upload_stream])?;

            let file = getRepository(this, &[])?
                .call("findOneBy", args![array! { "filename" => "somefile.txt" }])?;

            assert_instance_of(FILE, &file);

            assert_same("somefile.txt", file.call("getFilename", &[])?);
            assert_same(8, file.call("getLength", &[])?);
            assert_same(12_345, file.call("getChunkSize", &[])?);
            assert_equals_with_delta(new(DATE_TIME, &[])?, file.call("getUploadDate", &[])?, 1);
            assert_null(file.call("getMetadata", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testOpenUploadStreamUsesIdFromOptions() {
    run(&TEST, "testOpenUploadStreamUsesIdFromOptions", |this| {
        let upload_options = new(UPLOAD_OPTIONS, &[])?;
        upload_options.set("id", new(OBJECT_ID, args!["1234567890abcdef12345678"])?)?;

        let upload_stream = getRepository(this, &[])?
            .call("openUploadStream", args!["somefile.txt", upload_options])?;
        assert_is_resource(&upload_stream);

        fwrite(args![upload_stream, "contents"])?;
        fclose(args![upload_stream])?;

        let file = getRepository(this, &[])?
            .call("findOneBy", args![array! { "filename" => "somefile.txt" }])?;

        assert_instance_of(FILE, &file);

        assert_same("somefile.txt", file.call("getFilename", &[])?);
        assert_same("1234567890abcdef12345678", file.call("getId", &[])?);
        assert_same(8, file.call("getLength", &[])?);
        assert_same(12_345, file.call("getChunkSize", &[])?);
        assert_equals_with_delta(new(DATE_TIME, &[])?, file.call("getUploadDate", &[])?, 1);
        assert_null(file.call("getMetadata", &[])?);
        Ok(())
    });
}

#[test]
fn testOpenUploadStreamUsesChunkSizeFromOptions() {
    run(
        &TEST,
        "testOpenUploadStreamUsesChunkSizeFromOptions",
        |this| {
            let upload_options = new(UPLOAD_OPTIONS, &[])?;
            upload_options.set("chunkSizeBytes", 1234)?;

            let upload_stream = getRepository(this, &[])?
                .call("openUploadStream", args!["somefile.txt", upload_options])?;
            assert_is_resource(&upload_stream);

            fwrite(args![upload_stream, "contents"])?;
            fclose(args![upload_stream])?;

            let file = getRepository(this, &[])?
                .call("findOneBy", args![array! { "filename" => "somefile.txt" }])?;

            assert_instance_of(FILE, &file);

            assert_same("somefile.txt", file.call("getFilename", &[])?);
            assert_same(8, file.call("getLength", &[])?);
            assert_same(1234, file.call("getChunkSize", &[])?);
            assert_equals_with_delta(new(DATE_TIME, &[])?, file.call("getUploadDate", &[])?, 1);
            assert_null(file.call("getMetadata", &[])?);
            Ok(())
        },
    );
}

#[test]
fn testUploadFromStreamStoresFile() {
    run(&TEST, "testUploadFromStreamStoresFile", |this| {
        let mut file = Value::Null;
        let owner = new(USER, &[])?;
        this.dm().call("persist", args![owner])?;
        this.dm().call("flush", &[])?;

        let upload_options = new(UPLOAD_OPTIONS, &[])?;
        upload_options.set("metadata", new(FILE_METADATA, &[])?)?;

        upload_options
            .get("metadata")?
            .call("setOwner", args![owner])?;
        upload_options
            .get("metadata")?
            .call("getEmbedOne", &[])?
            .set("name", "Foo")?;

        let file_resource = fopen(args![
            concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
            "r"
        ])?;

        let result = (|| -> R<()> {
            file = getRepository(this, &[])?.call(
                "uploadFromStream",
                args!["somefile.txt", file_resource, upload_options],
            )?;

            Ok(())
        })();
        fclose(args![file_resource])?;
        result?;

        assert_instance_of(FILE, &file);

        let expected_size = filesize(args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")])?;

        // Check if the file is actually there
        assert_instance_of(
            FILE,
            getRepository(this, &[])?
                .call("findOneBy", args![array! { "filename" => "somefile.txt" }])?,
        );

        assert_same("somefile.txt", file.call("getFilename", &[])?);
        assert_same(&expected_size, file.call("getLength", &[])?);
        assert_same(12_345, file.call("getChunkSize", &[])?);
        assert_equals_with_delta(new(DATE_TIME, &[])?, file.call("getUploadDate", &[])?, 1);
        assert_instance_of(FILE_METADATA, file.call("getMetadata", &[])?);
        assert_instance_of(USER, file.call("getMetadata", &[])?.call("getOwner", &[])?);
        assert_same(
            "Foo",
            file.call("getMetadata", &[])?
                .call("getEmbedOne", &[])?
                .get("name")?,
        );

        let stream = tmpfile(&[])?;
        getRepository(this, &[])?
            .call("downloadToStream", args![file.call("getId", &[])?, stream])?;

        fseek(args![stream, 0])?;
        let stat = fstat(args![stream])?;
        assert_same(&expected_size, stat.at("size")?);
        fclose(args![stream])?;
        Ok(())
    });
}

#[test]
fn testOpenDownloadStreamAllowsReadingFile() {
    run(&TEST, "testOpenDownloadStreamAllowsReadingFile", |this| {
        let file = getRepository(this, &[])?.call(
            "uploadFromFile",
            args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")],
        )?;

        assert_instance_of(FILE, &file);

        let expected_size = filesize(args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")])?;

        let stream = getRepository(this, &[])?
            .call("openDownloadStream", args![file.call("getId", &[])?])?;

        fseek(args![stream, 0])?;
        let stat = fstat(args![stream])?;
        assert_same(&expected_size, stat.at("size")?);
        fclose(args![stream])?;
        Ok(())
    });
}

#[test]
fn testUploadFromStreamPassesChunkSize() {
    run(&TEST, "testUploadFromStreamPassesChunkSize", |this| {
        let mut file = Value::Null;
        let upload_options = new(UPLOAD_OPTIONS, &[])?;
        upload_options.set("metadata", new(FILE_METADATA, &[])?)?;
        upload_options.set("chunkSizeBytes", 1234)?;

        let file_resource = fopen(args![
            concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
            "r"
        ])?;

        let result = (|| -> R<()> {
            file = getRepository(this, &[])?.call(
                "uploadFromStream",
                args!["somefile.txt", file_resource, upload_options],
            )?;

            Ok(())
        })();
        fclose(args![file_resource])?;
        result?;

        assert_instance_of(FILE, &file);

        let expected_size = filesize(args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")])?;

        // Check if the file is actually there
        assert_instance_of(
            FILE,
            getRepository(this, &[])?
                .call("findOneBy", args![array! { "filename" => "somefile.txt" }])?,
        );

        assert_same("somefile.txt", file.call("getFilename", &[])?);
        assert_same(&expected_size, file.call("getLength", &[])?);
        assert_same(1234, file.call("getChunkSize", &[])?);
        assert_equals_with_delta(new(DATE_TIME, &[])?, file.call("getUploadDate", &[])?, 1);
        assert_instance_of(FILE_METADATA, file.call("getMetadata", &[])?);

        let stream = tmpfile(&[])?;
        getRepository(this, &[])?
            .call("downloadToStream", args![file.call("getId", &[])?, stream])?;

        fseek(args![stream, 0])?;
        let stat = fstat(args![stream])?;
        assert_same(&expected_size, stat.at("size")?);
        fclose(args![stream])?;
        Ok(())
    });
}

#[test]
fn testUploadFromFileWithoutFilenamePicksAFilename() {
    run(
        &TEST,
        "testUploadFromFileWithoutFilenamePicksAFilename",
        |this| {
            let file = getRepository(this, &[])?.call(
                "uploadFromFile",
                args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")],
            )?;

            let expected_size =
                filesize(args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")])?;

            assert_same(
                "DefaultGridFSRepositoryTest.php",
                file.call("getFilename", &[])?,
            );
            assert_same(&expected_size, file.call("getLength", &[])?);
            assert_same(12_345, file.call("getChunkSize", &[])?);

            // Check if the file is actually there
            assert_instance_of(
                FILE,
                getRepository(this, &[])?.call(
                    "findOneBy",
                    args![array! { "filename" => file.call("getFilename", &[])? }],
                )?,
            );
            Ok(())
        },
    );
}

#[test]
fn testUploadFromFileUsesProvidedFilename() {
    run(&TEST, "testUploadFromFileUsesProvidedFilename", |this| {
        let upload_options = new(UPLOAD_OPTIONS, &[])?;
        upload_options.set("chunkSizeBytes", 1234)?;

        let file = getRepository(this, &[])?.call(
            "uploadFromFile",
            args![
                concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
                "test.php",
                upload_options
            ],
        )?;

        assert_same("test.php", file.call("getFilename", &[])?);
        assert_same(1234, file.call("getChunkSize", &[])?);
        Ok(())
    });
}

#[test]
fn testReadingFileAllowsUpdatingMetadata() {
    run(&TEST, "testReadingFileAllowsUpdatingMetadata", |this| {
        let upload_options = new(UPLOAD_OPTIONS, &[])?;
        upload_options.set("metadata", new(FILE_METADATA, &[])?)?;

        let mut file = uploadFile(
            this,
            args![
                concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
                upload_options
            ],
        )?;
        file.call("getMetadata", &[])?
            .call("setOwner", args![new(USER, &[])?])?;

        this.dm().call("persist", args![file])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        file = getRepository(this, &[])?.call("find", args![file.call("getId", &[])?])?;

        assert_instance_of(FILE, &file);
        assert_instance_of(USER, file.call("getMetadata", &[])?.call("getOwner", &[])?);
        Ok(())
    });
}

#[test]
fn testDeletingFileAlsoDropsChunks() {
    run(&TEST, "testDeletingFileAlsoDropsChunks", |this| {
        let file = uploadFile(
            this,
            args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")],
        )?;

        this.dm().call("remove", args![file])?;
        this.dm().call("flush", &[])?;

        let bucket = this.dm().call("getDocumentBucket", args![FILE])?;

        assert_same(
            0,
            bucket.call("getFilesCollection", &[])?.call("count", &[])?,
        );
        assert_same(
            0,
            bucket
                .call("getChunksCollection", &[])?
                .call("count", &[])?,
        );
        Ok(())
    });
}

#[test]
fn testUploadMetadataForFileWithoutMetadata() {
    run(&TEST, "testUploadMetadataForFileWithoutMetadata", |this| {
        let upload_options = new(UPLOAD_OPTIONS, &[])?;
        upload_options.set("metadata", new(FILE_METADATA, &[])?)?;

        upload_options
            .get("metadata")?
            .call("getEmbedOne", &[])?
            .set("name", "Foo")?;

        let file_resource = fopen(args![
            concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
            "r"
        ])?;
        expect_exception(MAPPING_EXCEPTION)
            .message(sprintf(args![
                "No mapping found for field by DB name 'metadata' in class '%s'.",
                FILE_WITHOUT_METADATA
            ])?)
            .thrown_by(|| {
                let result = (|| -> R<()> {
                    getRepository(this, args![FILE_WITHOUT_METADATA])?.call(
                        "uploadFromStream",
                        args!["somefile.txt", file_resource, upload_options],
                    )?;
                    Ok(())
                })();
                fclose(args![file_resource])?;
                result?;
                Ok(())
            })?;
        Ok(())
    });
}

#[test]
fn testUploadFileWithoutChunkSize() {
    run(&TEST, "testUploadFileWithoutChunkSize", |this| {
        let file = getRepository(this, args![FILE_WITHOUT_CHUNK_SIZE])?.call(
            "uploadFromFile",
            args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")],
        )?;

        let expected_size = filesize(args![concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")])?;

        assert_same(
            "DefaultGridFSRepositoryTest.php",
            file.call("getFilename", &[])?,
        );
        assert_same(&expected_size, file.call("getLength", &[])?);
        assert_same(261_120, file.call("getChunkSize", &[])?);
        Ok(())
    });
}

#[test]
fn testReadingFileWithMetadata() {
    run(&TEST, "testReadingFileWithMetadata", |this| {
        let upload_options = new(UPLOAD_OPTIONS, &[])?;
        upload_options.set("metadata", new(FILE_METADATA, &[])?)?;
        upload_options
            .get("metadata")?
            .call("getEmbedOne", &[])?
            .set("name", "foo")?;

        let file = getRepository(this, &[])?.call(
            "uploadFromFile",
            args![
                concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
                Value::Null,
                upload_options
            ],
        )?;
        this.dm().call("detach", args![file])?;

        let retrieved_file =
            getRepository(this, &[])?.call("find", args![file.call("getId", &[])?])?;
        assert_instance_of(FILE, &retrieved_file);
        assert_instance_of(FILE_METADATA, retrieved_file.call("getMetadata", &[])?);
        assert_same(
            "foo",
            retrieved_file
                .call("getMetadata", &[])?
                .call("getEmbedOne", &[])?
                .get("name")?,
        );
        Ok(())
    });
}

fn getRepository(this: &Case, a: &[Value]) -> R {
    let class_name = param_or(a, 0, FILE);
    let repository = this.dm().call("getRepository", args![class_name])?;

    Ok(repository.clone())
}

fn uploadFile(this: &Case, a: &[Value]) -> R {
    let filename = param(a, 0);
    let upload_options = param(a, 1);
    let mut file = Value::Null;
    let file_resource = fopen(args![filename, "r"])?;

    let result = (|| -> R<()> {
        file = getRepository(this, &[])?.call(
            "uploadFromStream",
            args!["somefile.txt", file_resource, upload_options],
        )?;

        Ok(())
    })();
    fclose(args![file_resource])?;
    result?;

    assert_instance_of(FILE, &file);

    Ok(file.clone())
}
