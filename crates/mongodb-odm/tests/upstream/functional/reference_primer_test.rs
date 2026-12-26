//! Upstream: doctrine/mongodb-odm tests/Tests/Functional/ReferencePrimerTest.php

use crate::php::{test_case as base, *};

const ACCOUNT: &str = "Documents\\Account";
const AGENT: &str = "Documents\\Agent";
const BLOG_POST: &str = "Documents\\BlogPost";
const COMMENT: &str = "Documents\\Comment";
const CONFIGURABLE_PRODUCT: &str = "Documents\\Ecommerce\\ConfigurableProduct";
const CURRENCY: &str = "Documents\\Ecommerce\\Currency";
const STOCK_ITEM: &str = "Documents\\Ecommerce\\StockItem";
const EMBED_NAMED: &str = "Documents\\Functional\\EmbedNamed";
const FAVORITES_USER: &str = "Documents\\Functional\\FavoritesUser";
const REFERENCE: &str = "Documents\\Functional\\Reference";
const GROUP: &str = "Documents\\Group";
const GUEST_SERVER: &str = "Documents\\GuestServer";
const PROJECT: &str = "Documents\\Project";
const REFERENCE_USER: &str = "Documents\\ReferenceUser";
const SIMPLE_REFERENCE_USER: &str = "Documents\\SimpleReferenceUser";
const USER: &str = "Documents\\User";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const EMBEDDED_WHICH_REFERENCES: &str = "Documents\\Functional\\EmbeddedWhichReferences";
const READ_PREFERENCE: &str = "MongoDB\\Driver\\ReadPreference";
const READ_PREFERENCE_PRIMARY_PREFERRED: &str = "primaryPreferred";
const QUERY_HINT_READ_PREFERENCE: i64 = 3;
const CLASS_METADATA_TEST_UTIL: &str = "Doctrine\\ODM\\MongoDB\\Tests\\ClassMetadataTestUtil";
const CLASS_METADATA_REFERENCE_STORE_AS_DB_REF: &str = "dbRef";
const PHONENUMBER: &str = "Documents\\Phonenumber";
const OPTION: &str = "Documents\\Ecommerce\\Option";
const MONEY: &str = "Documents\\Ecommerce\\Money";
const DATE_TIME: &str = "DateTime";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Functional\\ReferencePrimerTest",
    set_up: setUp,
    ..TestClass::BASE
};

fn setUp(this: &Case, _: &[Value]) -> R {
    base::setUp(this, &[])?;

    // Creating collections before inserting data helps avoid aborted transactions on sharded clusters
    // Without this, the transaction fails because an "error from cluster data placement"
    let sm = this.dm().call("getSchemaManager", &[])?;
    sm.call("createDocumentCollection", args![ACCOUNT])?;
    sm.call("createDocumentCollection", args![AGENT])?;
    sm.call("createDocumentCollection", args![BLOG_POST])?;
    sm.call("createDocumentCollection", args![COMMENT])?;
    sm.call("createDocumentCollection", args![CONFIGURABLE_PRODUCT])?;
    sm.call("createDocumentCollection", args![CURRENCY])?;
    sm.call("createDocumentCollection", args![STOCK_ITEM])?;
    sm.call("createDocumentCollection", args![EMBED_NAMED])?;
    sm.call("createDocumentCollection", args![FAVORITES_USER])?;
    sm.call("createDocumentCollection", args![REFERENCE])?;
    sm.call("createDocumentCollection", args![GROUP])?;
    sm.call("createDocumentCollection", args![GUEST_SERVER])?;
    sm.call("createDocumentCollection", args![PROJECT])?;
    sm.call("createDocumentCollection", args![REFERENCE_USER])?;
    sm.call("createDocumentCollection", args![SIMPLE_REFERENCE_USER])?;
    sm.call("createDocumentCollection", args![USER])?;
    Ok(Value::Null)
}

#[test]
fn testPrimeReferencesShouldRequireReferenceMapping() {
    run(
        &TEST,
        "testPrimeReferencesShouldRequireReferenceMapping",
        |this| {
            let user = new(USER, &[])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
                this.dm()
                    .call("createQueryBuilder", args![USER])?
                    .call("field", args!["username"])?
                    .call("prime", args![true])?
                    .call("getQuery", &[])?
                    .call("toArray", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testPrimeReferencesShouldRequireOwningSideReferenceMapping() {
    run(
        &TEST,
        "testPrimeReferencesShouldRequireOwningSideReferenceMapping",
        |this| {
            let user = new(USER, &[])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;
            expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
                this.dm()
                    .call("createQueryBuilder", args![USER])?
                    .call("field", args!["simpleReferenceOneInverse"])?
                    .call("prime", args![true])?
                    .call("getQuery", &[])?
                    .call("toArray", &[])?;
                Ok(())
            })?;
            Ok(())
        },
    );
}

#[test]
fn testFieldPrimingCanBeToggled() {
    run(&TEST, "testFieldPrimingCanBeToggled", |this| {
        this.dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["account"])?
            .call("prime", args![true])?
            .call("prime", args![false])?;
        Ok(())
    });
}

#[test]
fn testPrimeReferencesWithDBRefObjects() {
    run(&TEST, "testPrimeReferencesWithDBRefObjects", |this| {
        let mut user = new(USER, &[])?;
        user.call("addGroup", args![new(GROUP, &[])?])?;
        user.call("addGroup", args![new(GROUP, &[])?])?;
        user.call("setAccount", args![new(ACCOUNT, &[])?])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["account"])?
            .call("prime", args![true])?
            .call("field", args!["groups"])?
            .call("prime", args![true])?;

        for (_, item) in qb.call("getQuery", &[])?.each()? {
            user = item;
            assert_true(base::isLazyObject(
                this,
                args![user.call("getAccount", &[])?],
            )?);
            assert_false(this.uow().call(
                "isUninitializedObject",
                args![user.call("getAccount", &[])?],
            )?);

            assert_count(2, user.call("getGroups", &[])?);

            // Since the Groups are primed before the PersistentCollection is
            // initialized, they will not be hydrated as proxy objects.
            for (_, group) in user.call("getGroups", &[])?.each()? {
                assert_false(base::isLazyObject(this, args![group])?);
                assert_instance_of(GROUP, &group);
            }
        }
        Ok(())
    });
}

#[test]
fn testPrimeReferencesWithSimpleReferences() {
    run(&TEST, "testPrimeReferencesWithSimpleReferences", |this| {
        let user1 = new(USER, &[])?;
        let user2 = new(USER, &[])?;
        let user3 = new(USER, &[])?;

        let mut simple_user = new(SIMPLE_REFERENCE_USER, &[])?;
        simple_user.call("setUser", args![user1])?;
        simple_user.call("addUser", args![user2])?;
        simple_user.call("addUser", args![user3])?;

        this.dm().call("persist", args![user1])?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("persist", args![user3])?;
        this.dm().call("persist", args![simple_user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![SIMPLE_REFERENCE_USER])?
            .call("field", args!["user"])?
            .call("prime", args![true])?
            .call("field", args!["users"])?
            .call("prime", args![true])?;

        for (_, item) in qb.call("getQuery", &[])?.each()? {
            simple_user = item;
            assert_true(base::isLazyObject(
                this,
                args![simple_user.call("getUser", &[])?],
            )?);
            assert_false(this.uow().call(
                "isUninitializedObject",
                args![simple_user.call("getUser", &[])?],
            )?);

            assert_count(2, simple_user.call("getUsers", &[])?);

            for (_, user) in simple_user.call("getUsers", &[])?.each()? {
                assert_false(base::isLazyObject(this, args![user])?);
                assert_instance_of(USER, &user);
            }
        }
        Ok(())
    });
}

#[test]
fn testPrimeReferencesNestedInNamedEmbeddedReference() {
    run(
        &TEST,
        "testPrimeReferencesNestedInNamedEmbeddedReference",
        |this| {
            let mut root = new(EMBED_NAMED, &[])?;

            let mut embedded1 = new(EMBEDDED_WHICH_REFERENCES, &[])?;
            root.set("embeddedDoc", embedded1.clone())?;
            let mut embedded2 = new(EMBEDDED_WHICH_REFERENCES, &[])?;
            root.write(
                &[property_step("embeddedDocs"), Step::Push],
                embedded2.clone(),
            )?;
            let mut embedded3 = new(EMBEDDED_WHICH_REFERENCES, &[])?;
            root.write(
                &[property_step("embeddedDocs"), Step::Push],
                embedded3.clone(),
            )?;

            let referenced11 = new(REFERENCE, &[])?;
            embedded1.set("referencedDoc", referenced11.clone())?;
            let referenced12 = new(REFERENCE, &[])?;
            embedded1.write(
                &[property_step("referencedDocs"), Step::Push],
                referenced12.clone(),
            )?;
            let referenced13 = new(REFERENCE, &[])?;
            embedded1.write(
                &[property_step("referencedDocs"), Step::Push],
                referenced13.clone(),
            )?;

            let referenced21 = new(REFERENCE, &[])?;
            embedded2.set("referencedDoc", referenced21.clone())?;
            let referenced22 = new(REFERENCE, &[])?;
            embedded2.write(
                &[property_step("referencedDocs"), Step::Push],
                referenced22.clone(),
            )?;
            let referenced23 = new(REFERENCE, &[])?;
            embedded2.write(
                &[property_step("referencedDocs"), Step::Push],
                referenced23.clone(),
            )?;

            let referenced31 = new(REFERENCE, &[])?;
            embedded3.set("referencedDoc", referenced31.clone())?;
            let referenced32 = new(REFERENCE, &[])?;
            embedded3.write(
                &[property_step("referencedDocs"), Step::Push],
                referenced32.clone(),
            )?;
            let referenced33 = new(REFERENCE, &[])?;
            embedded3.write(
                &[property_step("referencedDocs"), Step::Push],
                referenced33.clone(),
            )?;

            this.dm().call("persist", args![referenced33])?;
            this.dm().call("persist", args![referenced32])?;
            this.dm().call("persist", args![referenced31])?;
            this.dm().call("persist", args![referenced23])?;
            this.dm().call("persist", args![referenced22])?;
            this.dm().call("persist", args![referenced21])?;
            this.dm().call("persist", args![referenced13])?;
            this.dm().call("persist", args![referenced12])?;
            this.dm().call("persist", args![referenced11])?;
            this.dm().call("persist", args![embedded3])?;
            this.dm().call("persist", args![embedded2])?;
            this.dm().call("persist", args![embedded1])?;
            this.dm().call("persist", args![root])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![EMBED_NAMED])?
                .call("field", args!["embeddedDoc.referencedDoc"])?
                .call("prime", args![true])?
                .call("field", args!["embeddedDoc.referencedDocs"])?
                .call("prime", args![true])?
                .call("field", args!["embeddedDocs.referencedDoc"])?
                .call("prime", args![true])?
                .call("field", args!["embeddedDocs.referencedDocs"])?
                .call("prime", args![true])?;

            for (_, item) in qb.call("getQuery", &[])?.each()? {
                root = item;
                assert_false(base::isLazyObject(this, args![root.get("embeddedDoc")?])?);
                assert_instance_of(EMBEDDED_WHICH_REFERENCES, root.get("embeddedDoc")?);

                assert_count(2, root.get("embeddedDocs")?);
                for (_, embedded_doc) in root.get("embeddedDocs")?.each()? {
                    assert_false(base::isLazyObject(this, args![embedded_doc])?);
                    assert_instance_of(EMBEDDED_WHICH_REFERENCES, &embedded_doc);

                    assert_true(base::isLazyObject(
                        this,
                        args![embedded_doc.get("referencedDoc")?],
                    )?);
                    assert_false(this.uow().call(
                        "isUninitializedObject",
                        args![embedded_doc.get("referencedDoc")?],
                    )?);

                    assert_count(2, embedded_doc.get("referencedDocs")?);
                    for (_, referenced_doc) in embedded_doc.get("referencedDocs")?.each()? {
                        assert_false(base::isLazyObject(this, args![referenced_doc])?);
                        assert_instance_of(REFERENCE, &referenced_doc);
                    }
                }
            }
            Ok(())
        },
    );
}

#[test]
fn testPrimeReferencesWithDifferentStoreAsReferences() {
    run(
        &TEST,
        "testPrimeReferencesWithDifferentStoreAsReferences",
        |this| {
            let mut reference_user = new(REFERENCE_USER, &[])?;
            this.dm().call("persist", args![reference_user])?;

            let user1 = new(USER, &[])?;
            this.dm().call("persist", args![user1])?;
            reference_user.call("setUser", args![user1])?;

            let user2 = new(USER, &[])?;
            this.dm().call("persist", args![user2])?;
            reference_user.call("addUser", args![user2])?;

            let parent_user1 = new(USER, &[])?;
            this.dm().call("persist", args![parent_user1])?;
            reference_user.call("setParentUser", args![parent_user1])?;

            let parent_user2 = new(USER, &[])?;
            this.dm().call("persist", args![parent_user2])?;
            reference_user.call("addParentUser", args![parent_user2])?;

            let other_user1 = new(USER, &[])?;
            this.dm().call("persist", args![other_user1])?;
            reference_user.call("setOtherUser", args![other_user1])?;

            let other_user2 = new(USER, &[])?;
            this.dm().call("persist", args![other_user2])?;
            reference_user.call("addOtherUser", args![other_user2])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![REFERENCE_USER])?
                .call("field", args!["user"])?
                .call("prime", args![true])?
                .call("field", args!["users"])?
                .call("prime", args![true])?
                .call("field", args!["parentUser"])?
                .call("prime", args![true])?
                .call("field", args!["parentUsers"])?
                .call("prime", args![true])?
                .call("field", args!["otherUser"])?
                .call("prime", args![true])?
                .call("field", args!["otherUsers"])?
                .call("prime", args![true])?;

            for (_, item) in qb.call("getQuery", &[])?.each()? {
                reference_user = item;

                let mut user = reference_user.call("getUser", &[])?;
                assert_instance_of(USER, &user);
                assert_true(base::isLazyObject(this, args![user])?);
                assert_false(this.uow().call("isUninitializedObject", args![user])?);

                assert_count(1, reference_user.call("getUsers", &[])?);

                for (_, item) in reference_user.call("getUsers", &[])?.each()? {
                    user = item;
                    assert_false(base::isLazyObject(this, args![user])?);
                    assert_instance_of(USER, &user);
                }

                let parent_user = reference_user.call("getParentUser", &[])?;
                assert_true(base::isLazyObject(this, args![parent_user])?);
                assert_instance_of(USER, &parent_user);
                assert_false(
                    this.uow()
                        .call("isUninitializedObject", args![parent_user])?,
                );

                assert_count(1, reference_user.call("getParentUsers", &[])?);

                for (_, item) in reference_user.call("getParentUsers", &[])?.each()? {
                    user = item;
                    assert_false(base::isLazyObject(this, args![user])?);
                    assert_instance_of(USER, &user);
                }

                let other_user = reference_user.call("getOtherUser", &[])?;
                assert_instance_of(USER, &other_user);
                assert_true(base::isLazyObject(this, args![other_user])?);
                assert_false(
                    this.uow()
                        .call("isUninitializedObject", args![other_user])?,
                );

                assert_count(1, reference_user.call("getOtherUsers", &[])?);

                for (_, item) in reference_user.call("getOtherUsers", &[])?.each()? {
                    user = item;
                    assert_false(base::isLazyObject(this, args![user])?);
                    assert_instance_of(USER, &user);
                }
            }
            Ok(())
        },
    );
}

#[test]
fn testPrimeReferencesWithDiscriminatedReferenceMany() {
    run(
        &TEST,
        "testPrimeReferencesWithDiscriminatedReferenceMany",
        |this| {
            let group = new(GROUP, &[])?;
            let project = new(PROJECT, args!["foo"])?;

            let mut user = new(FAVORITES_USER, &[])?;
            user.call("addFavorite", args![group])?;
            user.call("addFavorite", args![project])?;

            this.dm().call("persist", args![group])?;
            this.dm().call("persist", args![project])?;
            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![FAVORITES_USER])?
                .call("field", args!["favorites"])?
                .call("prime", args![true])?;

            for (_, item) in qb.call("getQuery", &[])?.each()? {
                user = item;
                let favorites = user.call("getFavorites", &[])?.call("toArray", &[])?;

                assert_false(base::isLazyObject(this, args![favorites.at(0)?])?);
                assert_instance_of(GROUP, favorites.at(0)?);

                assert_false(base::isLazyObject(this, args![favorites.at(1)?])?);
                assert_instance_of(PROJECT, favorites.at(1)?);
            }
            Ok(())
        },
    );
}

#[test]
fn testPrimeReferencesWithDiscriminatedReferenceOne() {
    run(
        &TEST,
        "testPrimeReferencesWithDiscriminatedReferenceOne",
        |this| {
            let mut agent = new(AGENT, &[])?;
            agent.set("server", new(GUEST_SERVER, &[])?)?;

            this.dm().call("persist", args![agent.get("server")?])?;
            this.dm().call("persist", args![agent])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            let qb = this
                .dm()
                .call("createQueryBuilder", args![AGENT])?
                .call("field", args!["server"])?
                .call("prime", args![true])?;

            for (_, item) in qb.call("getQuery", &[])?.each()? {
                agent = item;
                assert_true(base::isLazyObject(this, args![agent.get("server")?])?);
                assert_false(
                    this.uow()
                        .call("isUninitializedObject", args![agent.get("server")?])?,
                );
            }
            Ok(())
        },
    );
}

#[test]
fn testPrimeReferencesIgnoresInitializedProxyObjects() {
    run(
        &TEST,
        "testPrimeReferencesIgnoresInitializedProxyObjects",
        |this| {
            let invoked = Reference::default();
            let mut user = new(USER, &[])?;
            user.call("addGroup", args![new(GROUP, &[])?])?;
            user.call("addGroup", args![new(GROUP, &[])?])?;

            this.dm().call("persist", args![user])?;
            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            this.dm()
                .call("createQueryBuilder", args![GROUP])?
                .call("getQuery", &[])?
                .call("toArray", &[])?;

            invoked.assign(0.to_value());
            let primer = {
                let invoked = invoked.clone();
                closure(move |a| {
                    let dm = param(a, 0);
                    let class_value = param(a, 1);
                    let ids = param(a, 2);
                    let hints = param(a, 3);
                    invoked.assign(ops::add(&invoked.value(), &Value::Int(1))?);
                    Ok(Value::Null)
                })
            };

            let qb = this
                .dm()
                .call("createQueryBuilder", args![USER])?
                .call("field", args!["groups"])?
                .call("prime", args![primer])?;

            for (_, item) in qb.call("getQuery", &[])?.each()? {
                user = item;
                assert_count(2, user.call("getGroups", &[])?);

                for (_, group) in user.call("getGroups", &[])?.each()? {
                    assert_false(base::isLazyObject(this, args![group])?);
                    assert_instance_of(GROUP, &group);
                }
            }

            assert_equals(0, invoked.value());
            Ok(())
        },
    );
}

#[test]
fn testPrimeReferencesInvokesPrimer() {
    run(&TEST, "testPrimeReferencesInvokesPrimer", |this| {
        let invoked_args = Reference::default();
        let group1 = new(GROUP, &[])?;
        let group2 = new(GROUP, &[])?;
        let account = new(ACCOUNT, &[])?;

        let user = new(USER, &[])?;
        user.call("addGroup", args![group1])?;
        user.call("addGroup", args![group2])?;
        user.call("setAccount", args![account])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;
        invoked_args.assign(array![]);
        let primer = {
            let invoked_args = invoked_args.clone();
            closure(move |a| {
                let dm = param(a, 0);
                let class_value = param(a, 1);
                let ids = param(a, 2);
                let hints = param(a, 3);
                invoked_args.write(&[Step::Push], rest(a, 0))?;
                Ok(Value::Null)
            })
        };

        // Note: using a secondary read preference here can cause issues when using transactions
        // Using a primaryPreferred works just as well to check if the hint is passed on to the primer
        let read_preference = new(READ_PREFERENCE, args![READ_PREFERENCE_PRIMARY_PREFERRED])?;
        this.dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["account"])?
            .call("prime", args![primer])?
            .call("field", args!["groups"])?
            .call("prime", args![primer])?
            .call("setReadPreference", args![read_preference])?
            .call("getQuery", &[])?
            .call("toArray", &[])?;

        assert_is_array(invoked_args.value().at(0)?);
        assert_is_array(invoked_args.value().at(1)?);
        assert_count(2, invoked_args.value());
        assert_array_has_key(
            QUERY_HINT_READ_PREFERENCE,
            invoked_args.value().at(0)?.at(3)?,
        );
        // The port passes a read preference as a value.
        assert_equals(
            &read_preference,
            invoked_args
                .value()
                .at(0)?
                .at(3)?
                .at(QUERY_HINT_READ_PREFERENCE)?,
        );

        let account_ids = array![account.call("getId", &[])?];
        let group_ids = array![group1.call("getId", &[])?, group2.call("getId", &[])?];

        assert_equals(&account_ids, invoked_args.value().at(0)?.at(2)?);
        assert_equals(&group_ids, invoked_args.value().at(1)?.at(2)?);
        Ok(())
    });
}

#[test]
fn testPrimeReferencesInFindAndModifyResult() {
    run(&TEST, "testPrimeReferencesInFindAndModifyResult", |this| {
        let mut group = new(GROUP, &[])?;
        let mut user = new(USER, &[])?;

        this.dm().call("persist", args![user])?;
        this.dm().call("persist", args![group])?;
        this.dm().call("flush", &[])?;

        let group_db_ref = this.dm().call("createReference", args![group, call_static(CLASS_METADATA_TEST_UTIL, "getFieldMapping", args![array! { "storeAs" => CLASS_METADATA_REFERENCE_STORE_AS_DB_REF, "targetDocument" => GROUP }])?])?;

        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("findAndUpdate", &[])?
            .call("returnNew", args![true])?
            .call("field", args!["groups"])?
            .call("push", args![group_db_ref])?
            .call("prime", args![true])?;

        user = qb.call("getQuery", &[])?.call("execute", &[])?;

        assert_count(1, user.call("getGroups", &[])?);

        for (_, item) in user.call("getGroups", &[])?.each()? {
            group = item;
            assert_false(base::isLazyObject(this, args![group])?);
            assert_instance_of(GROUP, &group);
        }
        Ok(())
    });
}

#[test]
fn testPrimeEmbeddedReferenceOneLevelDeep() {
    run(&TEST, "testPrimeEmbeddedReferenceOneLevelDeep", |this| {
        let user1 = new(USER, &[])?;
        let user2 = new(USER, &[])?;
        let phone = new(PHONENUMBER, args!["555-GET-THIS", user2])?;

        user1.call("addPhonenumber", args![phone])?;
        user1.call("setUsername", args!["SomeName"])?;

        this.dm().call("persist", args![user1])?;
        this.dm().call("persist", args![user2])?;
        this.dm().call("flush", &[])?;

        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![USER])?
            .call("field", args!["username"])?
            .call("equals", args!["SomeName"])?
            .call("field", args!["phonenumbers.lastCalledBy"])?
            .call("prime", args![true])?;

        let user = qb.call("getQuery", &[])?.call("getSingleResult", &[])?;

        let phonenumbers = user.call("getPhonenumbers", &[])?;

        assert_count(1, &phonenumbers);

        let phonenumber = phonenumbers.call("current", &[])?;

        assert_false(base::isLazyObject(this, args![phonenumber])?);
        assert_instance_of(PHONENUMBER, &phonenumber);
        Ok(())
    });
}

#[test]
fn testPrimeEmbeddedReferenceTwoLevelsDeep() {
    run(&TEST, "testPrimeEmbeddedReferenceTwoLevelsDeep", |this| {
        let mut product = new(CONFIGURABLE_PRODUCT, args!["Bundle"])?;

        product.call(
            "addOption",
            args![new(
                OPTION,
                args![
                    "Lens1",
                    new(MONEY, args![75.0, new(CURRENCY, args!["USD", 1])?])?,
                    new(
                        STOCK_ITEM,
                        args![
                            "Filter1",
                            new(MONEY, args![50.0, new(CURRENCY, args!["USD", 1])?])?,
                            1
                        ]
                    )?
                ]
            )?],
        )?;
        product.call(
            "addOption",
            args![new(
                OPTION,
                args![
                    "Lens2",
                    new(MONEY, args![120.0, new(CURRENCY, args!["USD", 1])?])?,
                    new(
                        STOCK_ITEM,
                        args![
                            "Filter2",
                            new(MONEY, args![100.0, new(CURRENCY, args!["USD", 1])?])?,
                            1
                        ]
                    )?
                ]
            )?],
        )?;
        product.call(
            "addOption",
            args![new(
                OPTION,
                args![
                    "Lens3",
                    new(MONEY, args![180.0, new(CURRENCY, args!["USD", 1])?])?,
                    new(
                        STOCK_ITEM,
                        args![
                            "Filter3",
                            new(MONEY, args![0.01, new(CURRENCY, args!["USD", 1])?])?,
                            1
                        ]
                    )?
                ]
            )?],
        )?;

        this.dm().call("persist", args![product])?;
        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        let qb = this
            .dm()
            .call("createQueryBuilder", args![CONFIGURABLE_PRODUCT])?
            .call("field", args!["name"])?
            .call("equals", args!["Bundle"])?
            .call("field", args!["options.money.currency"])?
            .call("prime", args![true])?;

        let query = qb.call("getQuery", &[])?;

        product = query.call("getSingleResult", &[])?;

        let option = product.call("getOption", args!["Lens2"])?;

        let money = option.call("getPrice", args![true])?;

        let currency = money.call("getCurrency", &[])?;

        assert_true(base::isLazyObject(this, args![currency])?);
        assert_instance_of(CURRENCY, &currency);
        assert_false(this.uow().call("isUninitializedObject", args![currency])?);
        Ok(())
    });
}

#[test]
fn testPrimeReferencesInReferenceMany() {
    run(&TEST, "testPrimeReferencesInReferenceMany", |this| {
        let comment_author = new(USER, &[])?;
        this.dm().call("persist", args![comment_author])?;

        let post_author = new(USER, &[])?;
        this.dm().call("persist", args![post_author])?;

        let mut comment = new(COMMENT, args!["foo", new(DATE_TIME, &[])?])?;
        comment.set("author", &comment_author)?;
        this.dm().call("persist", args![comment])?;

        let mut post = new(BLOG_POST, args!["foo"])?;
        post.call("setUser", args![post_author])?;
        post.call("addComment", args![comment])?;

        this.dm().call("flush", &[])?;
        this.dm().call("clear", &[])?;

        post = this.dm().call("find", args![BLOG_POST, post.get("id")?])?;
        assert_instance_of(BLOG_POST, &post);

        comment = post.get("comments")?.call("first", &[])?;
        assert_true(base::isLazyObject(this, args![comment.get("author")?])?);
        assert_false(
            this.uow()
                .call("isUninitializedObject", args![comment.get("author")?])?,
        );
        Ok(())
    });
}

#[test]
fn testPrimeReferencesInReferenceManyWithRepositoryMethodEager() {
    run(
        &TEST,
        "testPrimeReferencesInReferenceManyWithRepositoryMethodEager",
        |this| {
            let comment_author = new(USER, &[])?;
            this.dm().call("persist", args![comment_author])?;

            let post_author = new(USER, &[])?;
            this.dm().call("persist", args![post_author])?;

            let mut comment = new(COMMENT, args!["foo", new(DATE_TIME, &[])?])?;
            comment.set("author", &comment_author)?;
            this.dm().call("persist", args![comment])?;

            let mut post = new(BLOG_POST, args!["foo"])?;
            post.call("setUser", args![post_author])?;
            post.call("addComment", args![comment])?;

            this.dm().call("flush", &[])?;
            this.dm().call("clear", &[])?;

            post = this.dm().call("find", args![BLOG_POST, post.get("id")?])?;
            assert_instance_of(BLOG_POST, &post);

            comment = post.get("repoCommentsWithPrimer")?.call("first", &[])?;
            assert_true(base::isLazyObject(this, args![comment.get("author")?])?);
            assert_false(
                this.uow()
                    .call("isUninitializedObject", args![comment.get("author")?])?,
            );
            Ok(())
        },
    );
}
