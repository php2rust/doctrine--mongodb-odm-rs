//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/HasLifecycleCallbacksTest.php

use crate::php::*;

const HAS_LIFECYCLE_CALLBACKS_SUB_EXTENDS_SUPER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSubExtendsSuper";
const HAS_LIFECYCLE_CALLBACKS_SUB_EXTENDS_SUPER_ANNOTATED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSubExtendsSuperAnnotated";
const HAS_LIFECYCLE_CALLBACKS_SUB_ANNOTATED_EXTENDS_SUPER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSubAnnotatedExtendsSuper";
const HAS_LIFECYCLE_CALLBACKS_SUB_ANNOTATED_EXTENDS_SUPER_ANNOTATED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSubAnnotatedExtendsSuperAnnotated";
const HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_EXTENDS_SUPER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSubOverrideExtendsSuper";
const HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_EXTENDS_SUPER_ANNOTATED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSubOverrideExtendsSuperAnnotated";
const HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSubOverrideAnnotatedExtendsSuper";
const HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER_ANNOTATED: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSubOverrideAnnotatedExtendsSuperAnnotated";
const HAS_LIFECYCLE_CALLBACKS_SUPER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSuper";
const HAS_LIFECYCLE_CALLBACKS_SUPER_ANNOTATED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksSuperAnnotated";

/// The classes of the file.
pub fn declare() {
    class(HAS_LIFECYCLE_CALLBACKS_SUPER)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("invoked").default(array![]))
        .method("prePersist", |this, _| {
            this.clone()
                .write(&[property_step("invoked"), Step::Push], "super")?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUPER_ANNOTATED)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(property("invoked").default(array![]))
        .method("prePersist", |this, _| {
            this.clone()
                .write(&[property_step("invoked"), Step::Push], "super")?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUB_EXTENDS_SUPER)
        .extends(HAS_LIFECYCLE_CALLBACKS_SUPER)
        .attribute("Document", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUB_EXTENDS_SUPER_ANNOTATED)
        .extends(HAS_LIFECYCLE_CALLBACKS_SUPER_ANNOTATED)
        .attribute("Document", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUB_ANNOTATED_EXTENDS_SUPER)
        .extends(HAS_LIFECYCLE_CALLBACKS_SUPER)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUB_ANNOTATED_EXTENDS_SUPER_ANNOTATED)
        .extends(HAS_LIFECYCLE_CALLBACKS_SUPER_ANNOTATED)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_EXTENDS_SUPER)
        .extends(HAS_LIFECYCLE_CALLBACKS_SUPER)
        .attribute("Document", named! {})
        .method("prePersist", |this, _| {
            this.clone()
                .write(&[property_step("invoked"), Step::Push], "sub")?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_EXTENDS_SUPER_ANNOTATED)
        .extends(HAS_LIFECYCLE_CALLBACKS_SUPER_ANNOTATED)
        .attribute("Document", named! {})
        .method("prePersist", |this, _| {
            this.clone()
                .write(&[property_step("invoked"), Step::Push], "sub")?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER)
        .extends(HAS_LIFECYCLE_CALLBACKS_SUPER)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .method("prePersist", |this, _| {
            this.clone()
                .write(&[property_step("invoked"), Step::Push], "sub")?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .declare();
    class(HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER_ANNOTATED)
        .extends(HAS_LIFECYCLE_CALLBACKS_SUPER_ANNOTATED)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .method("prePersist", |this, _| {
            this.clone()
                .write(&[property_step("invoked"), Step::Push], "sub")?;
            Ok(Value::Null)
        })
        .method_attribute("prePersist", "PrePersist", named! {})
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\Ticket\\HasLifecycleCallbacksTest",
    ..TestClass::BASE
};

#[test]
fn testHasLifecycleCallbacksSubExtendsSuper() {
    run(&TEST, "testHasLifecycleCallbacksSubExtendsSuper", |this| {
        let document = new(HAS_LIFECYCLE_CALLBACKS_SUB_EXTENDS_SUPER, &[])?;
        this.dm().call("persist", args![document])?;
        this.dm().call("flush", &[])?;

        // Neither class is annotated. No callback is invoked.
        assert_empty(document.get("invoked")?);
        Ok(())
    });
}

#[test]
fn testHasLifecycleCallbacksSubExtendsSuperAnnotated() {
    run(
        &TEST,
        "testHasLifecycleCallbacksSubExtendsSuperAnnotated",
        |this| {
            let document = new(HAS_LIFECYCLE_CALLBACKS_SUB_EXTENDS_SUPER_ANNOTATED, &[])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            // The sub-class is not annotated, so the callback in the annotated
            // super-class is invokved.
            assert_count(1, document.get("invoked")?);
            assert_equals("super", document.get("invoked")?.at(0)?);
            Ok(())
        },
    );
}

#[test]
fn testHasLifecycleCallbacksSubAnnotatedExtendsSuper() {
    run(
        &TEST,
        "testHasLifecycleCallbacksSubAnnotatedExtendsSuper",
        |this| {
            let document = new(HAS_LIFECYCLE_CALLBACKS_SUB_ANNOTATED_EXTENDS_SUPER, &[])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            // The sub-class is annotated, but the method is declared in the super-
            // class, which is not annotated. No callback is invoked.
            assert_empty(document.get("invoked")?);
            Ok(())
        },
    );
}

#[test]
fn testHasLifecycleCallbacksSubAnnotatedExtendsSuperAnnotated() {
    run(
        &TEST,
        "testHasLifecycleCallbacksSubAnnotatedExtendsSuperAnnotated",
        |this| {
            let document = new(
                HAS_LIFECYCLE_CALLBACKS_SUB_ANNOTATED_EXTENDS_SUPER_ANNOTATED,
                &[],
            )?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            // The sub-class is annotated, but it doesn't override the method, so
            // the callback in the annotated super-class is invoked.
            assert_count(1, document.get("invoked")?);
            assert_equals("super", document.get("invoked")?.at(0)?);
            Ok(())
        },
    );
}

#[test]
fn testHasLifecycleCallbacksSubOverrideExtendsSuper() {
    run(
        &TEST,
        "testHasLifecycleCallbacksSubOverrideExtendsSuper",
        |this| {
            let document = new(HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_EXTENDS_SUPER, &[])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            // Neither class is annotated. No callback is invoked.
            assert_empty(document.get("invoked")?);
            Ok(())
        },
    );
}

#[test]
fn testHasLifecycleCallbacksSubOverrideExtendsSuperAnnotated() {
    run(
        &TEST,
        "testHasLifecycleCallbacksSubOverrideExtendsSuperAnnotated",
        |this| {
            let document = new(
                HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_EXTENDS_SUPER_ANNOTATED,
                &[],
            )?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            // The sub-class is invoked because it overrides the method in the
            // annotated super-class.
            assert_count(1, document.get("invoked")?);
            assert_equals("sub", document.get("invoked")?.at(0)?);
            Ok(())
        },
    );
}

#[test]
fn testHasLifecycleCallbacksSubOverrideAnnotatedExtendsSuper() {
    run(
        &TEST,
        "testHasLifecycleCallbacksSubOverrideAnnotatedExtendsSuper",
        |this| {
            let document = new(
                HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER,
                &[],
            )?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            // The sub-class is invoked because it overrides the method and is
            // annotated.
            assert_count(1, document.get("invoked")?);
            assert_equals("sub", document.get("invoked")?.at(0)?);
            Ok(())
        },
    );
}

#[test]
fn testHasLifecycleCallbacksSubOverrideAnnotatedExtendsSuperAnnotated() {
    run(
        &TEST,
        "testHasLifecycleCallbacksSubOverrideAnnotatedExtendsSuperAnnotated",
        |this| {
            let document = new(
                HAS_LIFECYCLE_CALLBACKS_SUB_OVERRIDE_ANNOTATED_EXTENDS_SUPER_ANNOTATED,
                &[],
            )?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            // Since both classes are annotated and declare the method, the callback
            // is registered twice but the sub-class should be invoked only once.
            assert_count(1, document.get("invoked")?);
            assert_equals("sub", document.get("invoked")?.at(0)?);
            Ok(())
        },
    );
}
