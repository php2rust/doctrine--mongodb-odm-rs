//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ChangeTrackingNotifyTest.php

use crate::php::*;

const NOTIFY_CHANGE_TRACKING_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\NotifyChangeTrackingDocument";
const NOTIFY_PROPERTY_CHANGED: &str = "Doctrine\\Persistence\\NotifyPropertyChanged";

/// The classes of the file.
pub fn declare() {
    class(NOTIFY_CHANGE_TRACKING_DOCUMENT)
        .implements(NOTIFY_PROPERTY_CHANGED)
        .attribute("Document", named! {})
        .attribute("ChangeTrackingPolicy", named! { value: "NOTIFY" })
        .property(property("id").private().attribute("Id", named! {}))
        .property(
            property("count")
                .private()
                .attribute("Field", named! { r#type: "int", strategy: "increment" }),
        )
        .property(property("listeners").private().default(array![]))
        .method("getId", |this, _| this.get("id"))
        .method("getCount", |this, _| this.get("count"))
        .method("incrementCount", |this, a| {
            let amount = param_or(a, 0, 1);
            let new_value = ops::add(
                &match coalesce(|| Ok(this.get("count")?)) {
                    Some(value) => value,
                    None => 0.to_value(),
                },
                &amount.clone(),
            )?;

            for (_, listener) in this.get("listeners")?.each()? {
                listener.call(
                    "propertyChanged",
                    args![this, "count", this.get("count")?, new_value],
                )?;
            }

            this.set("count", &new_value)?;
            Ok(Value::Null)
        })
        .method("addPropertyChangedListener", |this, a| {
            let listener = param(a, 0);
            this.clone()
                .write(&[property_step("listeners"), Step::Push], &listener)?;
            Ok(Value::Null)
        })
        .declare();
}

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ChangeTrackingNotifyTest",
    ..TestClass::BASE
};

#[test]
fn testOriginalValueIsKeptWhenAFieldChangesTwiceBeforeFlush() {
    run(
        &TEST,
        "testOriginalValueIsKeptWhenAFieldChangesTwiceBeforeFlush",
        |this| {
            let mut document = new(NOTIFY_CHANGE_TRACKING_DOCUMENT, &[])?;
            this.dm().call("persist", args![document])?;
            this.dm().call("flush", &[])?;

            let id = document.call("getId", &[])?;

            document.call("incrementCount", &[])?;
            document.call("incrementCount", args![2])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            document = this
                .dm()
                .call("find", args![NOTIFY_CHANGE_TRACKING_DOCUMENT, id])?;

            assert_instance_of(NOTIFY_CHANGE_TRACKING_DOCUMENT, &document);
            assert_same(3, document.call("getCount", &[])?);
            Ok(())
        },
    );
}
