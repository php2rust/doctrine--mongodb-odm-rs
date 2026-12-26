//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/CollectionPerClassInheritanceDeprecationTest.php

use crate::php::*;

const CLASS_METADATA_FACTORY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadataFactory";
const COLLECTION_PER_CLASS_DEPRECATED_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\CollectionPerClassDeprecatedDocument";

/// The classes of the file.
pub fn declare() {
    class(COLLECTION_PER_CLASS_DEPRECATED_DOCUMENT)
        .attribute("Document", named! {})
        .attribute("InheritanceType", named! { value: "COLLECTION_PER_CLASS" })
        .property(property("id").private().attribute("Id", named! {}))
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\CollectionPerClassInheritanceDeprecationTest",
    ..TestClass::BASE
};

#[test]
fn testCollectionPerClassInheritanceEmitsDeprecation() {
    run(
        &TEST,
        "testCollectionPerClassInheritanceEmitsDeprecation",
        |this| {
            let mut errors = Value::Null;
            let factory = new(CLASS_METADATA_FACTORY, &[])?;
            factory.call("setDocumentManager", args![this.dm()])?;
            factory.call(
                "setConfiguration",
                args![this.dm().call("getConfiguration", &[])?],
            )?;

            {
                let captured = capture_deprecations(
                    &({
                        let factory = factory.clone();
                        closure(move |_| {
                            factory.call(
                                "getMetadataFor",
                                args![COLLECTION_PER_CLASS_DEPRECATED_DOCUMENT],
                            )
                        })
                    }),
                )?;
                errors = captured.1;
                captured.0
            };

            assert_contains(
                sprintf(args![
                    r#"Since doctrine/mongodb-odm 2.17: COLLECTION_PER_CLASS inheritance type used in class "%s" is deprecated with no replacement. Remove the InheritanceType attribute/annotation: each class is already mapped to its own collection."#,
                    COLLECTION_PER_CLASS_DEPRECATED_DOCUMENT
                ])?,
                &errors,
            );
            Ok(())
        },
    );
}
