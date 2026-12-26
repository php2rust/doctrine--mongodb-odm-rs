//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/Symfony/AbstractDriverTestCase.php tests/Tests/Mapping/Symfony/XmlDriverTest.php

use std::fs::{File, create_dir_all, remove_dir_all};
use std::path::PathBuf;

use php2rs_doctrine_mongodb_odm::mapping::xml_driver::XmlDriver;
use php2rs_doctrine_persistence::mapping::driver::FileDriver;

const FILE_EXTENSION: &str = XmlDriver::SIMPLIFIED_DEFAULT_FILE_EXTENSION;

/// `$this->dir`, removed after the test.
struct Directory(PathBuf);

impl Directory {
    fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "abstract_driver_test-{test}-{}",
            std::process::id()
        ));
        create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> String {
        self.0.to_str().unwrap().to_owned()
    }

    /// `touch($filename = $this->dir . '/' . $name . $this->getFileExtension())`.
    fn touch(&self, name: &str) -> String {
        let filename = format!("{}/{name}{FILE_EXTENSION}", self.path());
        File::create(&filename).unwrap();
        filename
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}

/// `getDriver($paths)`: the directory of each namespace.
fn driver(paths: &[(&str, &str)]) -> FileDriver<XmlDriver> {
    let prefixes: Vec<(String, String)> = paths
        .iter()
        .map(|(namespace, path)| ((*path).to_owned(), (*namespace).to_owned()))
        .collect();
    XmlDriver::simplified(&prefixes, FILE_EXTENSION).unwrap()
}

fn find(driver: &FileDriver<XmlDriver>, class: &str) -> Result<String, String> {
    driver
        .get_locator()
        .find_mapping_file(class)
        .map_err(|error| {
            assert_eq!(
                error.class,
                "Doctrine\\Persistence\\Mapping\\MappingException"
            );
            error.message.to_string_lossy().into_owned()
        })
}

#[test]
fn testFindMappingFile() {
    let dir = Directory::new("file");
    let driver = driver(&[
        ("MyNamespace\\MySubnamespace\\DocumentFoo", "foo"),
        ("MyNamespace\\MySubnamespace\\Document", &dir.path()),
    ]);
    let filename = dir.touch("Foo");
    assert_eq!(
        find(&driver, "MyNamespace\\MySubnamespace\\Document\\Foo"),
        Ok(filename)
    );
}

#[test]
fn testFindMappingFileInSubnamespace() {
    let dir = Directory::new("subnamespace");
    let driver = driver(&[("MyNamespace\\MySubnamespace\\Document", &dir.path())]);
    let filename = dir.touch("Foo.Bar");
    assert_eq!(
        find(&driver, "MyNamespace\\MySubnamespace\\Document\\Foo\\Bar"),
        Ok(filename)
    );
}

#[test]
fn testFindMappingFileNamespacedFoundFileNotFound() {
    let dir = Directory::new("not_found");
    let driver = driver(&[("MyNamespace\\MySubnamespace\\Document", &dir.path())]);
    let message = find(&driver, "MyNamespace\\MySubnamespace\\Document\\Foo").unwrap_err();
    assert!(message.contains("No mapping file found named"), "{message}");
}

#[test]
fn testFindMappingNamespaceNotFound() {
    let dir = Directory::new("namespace");
    let driver = driver(&[("MyNamespace\\MySubnamespace\\Document", &dir.path())]);
    let message = find(&driver, "MyOtherNamespace\\MySubnamespace\\Document\\Foo").unwrap_err();
    assert!(
        message.contains(&format!(
            "No mapping file found named 'Foo{FILE_EXTENSION}' for class 'MyOtherNamespace\\MySubnamespace\\Document\\Foo'."
        )),
        "{message}"
    );
}
