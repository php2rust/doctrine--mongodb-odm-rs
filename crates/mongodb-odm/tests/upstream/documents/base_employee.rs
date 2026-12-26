//! Upstream: doctrine/mongodb-odm tests/Documents/BaseEmployee.php

use crate::php::*;

const BASE_EMPLOYEE: &str = "Documents\\BaseEmployee";
const ADDRESS: &str = "Documents\\Address";

/// The classes of the file.
pub fn declare() {
    class(BASE_EMPLOYEE)
        .is_abstract()
        .attribute("MappedSuperclass", named! {})
        .property(property("id").protected().attribute("Id", named! {}))
        .property(
            property("changes")
                .protected()
                .default(0)
                .attribute("Field", named! { r#type: "int", strategy: "increment" }),
        )
        .property(
            property("notes")
                .protected()
                .default(array![])
                .attribute("Field", named! { r#type: "collection" }),
        )
        .property(
            property("name")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .property(
            property("salary")
                .protected()
                .attribute("Field", named! { r#type: "float" }),
        )
        .property(
            property("started")
                .protected()
                .attribute("Field", named! { r#type: "date" }),
        )
        .property(
            property("left")
                .protected()
                .attribute("Field", named! { r#type: "date" }),
        )
        .property(
            property("address")
                .protected()
                .attribute("EmbedOne", named! { targetDocument: ADDRESS }),
        )
        .method("getId", |this, _| this.get("id"))
        .method("setId", |this, a| {
            let val = param(a, 0);
            this.set("id", &val)?;

            Ok(this.clone())
        })
        .method("getChanges", |this, _| this.get("changes"))
        .method("incrementChanges", |this, a| {
            let num = param(a, 0);
            this.set("changes", ops::add(&this.get("changes")?, &num.clone())?)?;

            Ok(this.clone())
        })
        .method("getNotes", |this, _| this.get("notes"))
        .method("addNote", |this, a| {
            let note = param(a, 0);
            this.clone()
                .write(&[property_step("notes"), Step::Push], &note)?;

            Ok(this.clone())
        })
        .method("getName", |this, _| this.get("name"))
        .method("setName", |this, a| {
            let val = param(a, 0);
            this.set("name", &val)?;

            Ok(this.clone())
        })
        .method("getSalary", |this, _| this.get("salary"))
        .method("setSalary", |this, a| {
            let val = param(a, 0);
            this.set("salary", &val)?;

            Ok(this.clone())
        })
        .method("getStarted", |this, _| this.get("started"))
        .method("setStarted", |this, a| {
            let val = param(a, 0);
            this.set("started", &val)?;

            Ok(this.clone())
        })
        .method("getLeft", |this, _| this.get("left"))
        .method("setLeft", |this, a| {
            let val = param(a, 0);
            this.set("left", &val)?;

            Ok(this.clone())
        })
        .method("getAddress", |this, _| this.get("address"))
        .method("setAddress", |this, a| {
            let val = param(a, 0);
            this.set("address", &val)?;

            Ok(this.clone())
        })
        .declare();
}
