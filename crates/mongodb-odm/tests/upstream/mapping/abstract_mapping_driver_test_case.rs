//! Upstream: doctrine/mongodb-odm tests/Tests/Mapping/AbstractMappingDriverTestCase.php

use crate::php::{test_case as base, *};

const ABSTRACT_MAPPING_DRIVER_USER: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverUser";
const CLASS_METADATA_INHERITANCE_TYPE_NONE: i64 = 1;
const ADDRESS: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\Address";
const GROUP: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\Group";
const PHONENUMBER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\Phonenumber";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";
const USER_TYPED: &str = "Documents\\UserTyped";
const TYPE_ID: &str = "id";
const TYPE_STRING: &str = "string";
const TYPE_DATE: &str = "date";
const TYPE_DATE_IMMUTABLE: &str = "date_immutable";
const TYPE_HASH: &str = "hash";
const TYPE_BOOL: &str = "bool";
const TYPE_FLOAT: &str = "float";
const CUSTOM_COLLECTION: &str = "Documents\\CustomCollection";
const HOME_PHONENUMBER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\HomePhonenumber";
const WORK_PHONENUMBER: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\WorkPhonenumber";
const ABSTRACT_MAPPING_DRIVER_FILE: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverFile";
const ABSTRACT_MAPPING_DRIVER_FILE_METADATA: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverFileMetadata";
const ABSTRACT_MAPPING_DRIVER_FILE_WITH_CUSTOM_REPOSITORY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverFileWithCustomRepository";
const ABSTRACT_MAPPING_DRIVER_GRID_FS_REPOSITORY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverGridFSRepository";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\MappingException";
const ABSTRACT_MAPPING_DRIVER_DUPLICATE_DATABASE_NAME: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverDuplicateDatabaseName";
const ABSTRACT_MAPPING_DRIVER_DUPLICATE_DATABASE_NAME_NOT_SAVED: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverDuplicateDatabaseNameNotSaved";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\DocumentRepository";
const ABSTRACT_MAPPING_DRIVER_VIEW_WITHOUT_REPOSITORY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverViewWithoutRepository";
const VIEW_REPOSITORY: &str = "Doctrine\\ODM\\MongoDB\\Repository\\ViewRepository";
const ABSTRACT_MAPPING_DRIVER_VIEW_WITH_WRONG_REPOSITORY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverViewWithWrongRepository";
const ABSTRACT_MAPPING_DRIVER_VIEW_WITHOUT_ROOT_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverViewWithoutRootClass";
const ABSTRACT_MAPPING_DRIVER_VIEW_WITH_NON_EXISTING_ROOT_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverViewWithNonExistingRootClass";
const ABSTRACT_MAPPING_DRIVER_VIEW: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverView";
const CLASS_METADATA_STORAGE_STRATEGY_SET: &str = "set";
const CARD: &str = "Documents\\Card";
const SUIT: &str = "Documents\\Suit";
const ENUM_PROPERTY_ACCESSOR: &str =
    "Doctrine\\ODM\\MongoDB\\Mapping\\PropertyAccessors\\EnumPropertyAccessor";
const ABSTRACT_MAPPING_DRIVER_TIME_SERIES_DOCUMENT_WITH_GRANULARITY: &str = "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverTimeSeriesDocumentWithGranularity";
const TIME_SERIES: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\Attribute\\TimeSeries";
const GRANULARITY: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\TimeSeries\\Granularity";
const ABSTRACT_MAPPING_DRIVER_TIME_SERIES_DOCUMENT_WITH_BUCKET: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverTimeSeriesDocumentWithBucket";
const CLASS_METADATA_VECTOR_SIMILARITY_EUCLIDEAN: &str = "euclidean";
const CLASS_METADATA_VECTOR_QUANTIZATION_SCALAR: &str = "scalar";
const CLASS_METADATA_VECTOR_AUTOEMBEDDING_MODALITY_TEXT: &str = "text";
const PHONENUMBER_COLLECTION: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\PhonenumberCollection";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const INVALID_MAPPING_DOCUMENT: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\InvalidMappingDocument";
const DEFAULT_GRID_FS_REPOSITORY: &str =
    "Doctrine\\ODM\\MongoDB\\Repository\\DefaultGridFSRepository";
const ABSTRACT_MAPPING_DRIVER_SUPER_CLASS: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverSuperClass";
const ABSTRACT_MAPPING_DRIVER_VIEW_REPOSITORY: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverViewRepository";

/// The classes of the file.
pub fn declare() {
    // @ODM\Document(collection="cms_users", writeConcern=1, readOnly=true)
    // @ODM\DiscriminatorField("discr")
    // @ODM\DiscriminatorMap({"default"="Doctrine\ODM\MongoDB\Tests\Mapping\AbstractMappingDriverUser"})
    // @ODM\DefaultDiscriminatorValue("default")
    // @ODM\HasLifecycleCallbacks
    // @ODM\Index(keys={"createdAt"="asc"},expireAfterSeconds=3600)
    // @ODM\Index(keys={"lock"="asc"},partialFilterExpression={"version"={"$gt"=1},"discr"={"$eq"="default"}})
    // @ODM\SearchIndex(dynamic=true, analyzer="lucene.standard", searchAnalyzer="lucene.standard", storedSource=true)
    // @ODM\SearchIndex(
    // name="usernameAndPhoneNumbers",
    // fields={
    // "username"={
    // {
    // "type"="string",
    // "multi"={
    // "english"={"type"="string", "analyzer"="lucene.english"},
    // "french"={"type"="string", "analyzer"="lucene.french"},
    // },
    // },
    // {"type"="autocomplete"},
    // },
    // "embedded_phone_number"={"type"="embeddedDocuments", "dynamic"=true},
    // },
    // storedSource={"include"={"username"}},
    // synonyms={
    // {"name"="mySynonyms", "analyzer"="lucene.english", "source"={"collection"="synonyms"}},
    // },
    // )
    // @ODM\VectorSearchIndex(
    // fields={
    // {
    // "type"="vector",
    // "path"="embedding",
    // "numDimensions"=1536,
    // "similarity"="euclidean",
    // "quantization"="scalar",
    // "hnswOptions"={"maxEdges"=16, "numEdgeCandidates"=200, },
    // },
    // {"type"="filter", "path"="name"},
    // {"type"="filter", "path"="email"},
    // },
    // name="embeddingIndex",
    // )
    // @ODM\VectorSearchIndex(
    // fields={
    // {"type"="autoEmbed", "path"="content", "modality"="text", "model"="voyage-4"},
    // {"type"="filter", "path"="name"},
    // },
    // name="autoEmbedIndex",
    // )
    // @ODM\ShardKey(keys={"name"="asc"},unique=true,numInitialChunks=4096)
    // @ODM\ReadPreference("primaryPreferred", tags={
    // { "dc"="east" },
    // { "dc"="west" },
    // {  }
    // })
    class(ABSTRACT_MAPPING_DRIVER_USER)
        .attribute("Document", named! { collection: "cms_users", writeConcern: 1, readOnly: true })
        .attribute("DiscriminatorField", named! { value: "discr" })
        .attribute("DiscriminatorMap", named! { value: array! { "default" => ABSTRACT_MAPPING_DRIVER_USER } })
        .attribute("DefaultDiscriminatorValue", named! { value: "default" })
        .attribute("HasLifecycleCallbacks", named! {})
        .attribute("Index", named! { keys: array! { "createdAt" => "asc" }, expireAfterSeconds: 3600 })
        .attribute("Index", named! { keys: array! { "lock" => "asc" }, partialFilterExpression: array! { "version" => array! { "$gt" => 1 }, "discr" => array! { "$eq" => "default" } } })
        .attribute("SearchIndex", named! { dynamic: true, analyzer: "lucene.standard", searchAnalyzer: "lucene.standard", storedSource: true })
        .attribute("SearchIndex", named! { name: "usernameAndPhoneNumbers", fields: array! { "username" => array![array! { "type" => "string", "multi" => array! { "english" => array! { "type" => "string", "analyzer" => "lucene.english" }, "french" => array! { "type" => "string", "analyzer" => "lucene.french" } } }, array! { "type" => "autocomplete" }], "embedded_phone_number" => array! { "type" => "embeddedDocuments", "dynamic" => true } }, storedSource: array! { "include" => array!["username"] }, synonyms: array![array! { "name" => "mySynonyms", "analyzer" => "lucene.english", "source" => array! { "collection" => "synonyms" } }] })
        .attribute("VectorSearchIndex", named! { fields: array![array! { "type" => "vector", "path" => "embedding", "numDimensions" => 1536, "similarity" => CLASS_METADATA_VECTOR_SIMILARITY_EUCLIDEAN, "quantization" => CLASS_METADATA_VECTOR_QUANTIZATION_SCALAR, "hnswOptions" => array! { "maxEdges" => 16, "numEdgeCandidates" => 200 } }, array! { "type" => "filter", "path" => "name" }, array! { "type" => "filter", "path" => "email" }], name: "embeddingIndex" })
        .attribute("VectorSearchIndex", named! { fields: array![array! { "type" => "autoEmbed", "path" => "content", "modality" => CLASS_METADATA_VECTOR_AUTOEMBEDDING_MODALITY_TEXT, "model" => "voyage-4" }, array! { "type" => "filter", "path" => "name" }], name: "autoEmbedIndex" })
        .attribute("ShardKey", named! { keys: array! { "name" => "asc" }, unique: true, numInitialChunks: 4096 })
        .attribute("ReadPreference", named! { value: "primaryPreferred", tags: array![array! { "dc" => "east" }, array! { "dc" => "west" }, array![]] })
        .property(property("identifier")
            .attribute("Id", named! {}))
        .property(property("version")
            .attribute("Version", named! {})
            .attribute("Field", named! { r#type: "int" }))
        .property(property("lock")
            .attribute("Lock", named! {})
            .attribute("Field", named! { r#type: "int" }))
        .property(property("name")
            .attribute("Field", named! { name: "username", r#type: "string" })
            .attribute("UniqueIndex", named! { order: "desc" }))
        .property(property("email")
            .attribute("Field", named! { r#type: "string" })
            .attribute("UniqueIndex", named! { order: "desc" }))
        .property(property("mysqlProfileId")
            .attribute("Field", named! { r#type: "int" })
            .attribute("UniqueIndex", named! { order: "desc" }))
        .property(property("address")
            .attribute("ReferenceOne", named! { targetDocument: ADDRESS, cascade: array!["remove"] }))
        .property(property("phonenumbers")
            .attribute("ReferenceMany", named! { collectionClass: PHONENUMBER_COLLECTION, cascade: array!["persist"], discriminatorField: "discr", discriminatorMap: array! { "home" => HOME_PHONENUMBER, "work" => WORK_PHONENUMBER }, defaultDiscriminatorValue: "home" }))
        .property(property("groups")
            .attribute("ReferenceMany", named! { targetDocument: GROUP, cascade: array!["all"] }))
        .property(property("morePhoneNumbers")
            .attribute("ReferenceMany", named! { targetDocument: PHONENUMBER, collectionClass: PHONENUMBER_COLLECTION, name: "more_phone_numbers" }))
        .property(property("embeddedPhonenumber")
            .attribute("EmbedMany", named! { targetDocument: PHONENUMBER, name: "embedded_phone_number" }))
        .property(property("otherPhonenumbers")
            .attribute("EmbedMany", named! { discriminatorField: "discr", discriminatorMap: array! { "home" => HOME_PHONENUMBER, "work" => WORK_PHONENUMBER }, defaultDiscriminatorValue: "home" }))
        .property(property("createdAt")
            .attribute("Field", named! { r#type: "date" }))
        .property(property("roles").default(array![])
            .attribute("Field", named! { r#type: "collection" }))
        .property(property("embedding").default(array![])
            .attribute("Field", named! { r#type: "collection" }))
    // @ODM\PrePersist

        .method("doStuffOnPrePersist", |_, _| {

        Ok(Value::Null)
    })
        .method_attribute("doStuffOnPrePersist", "PrePersist", named! {})
    // @ODM\PrePersist

        .method("doOtherStuffOnPrePersistToo", |_, _| {

        Ok(Value::Null)
    })
        .method_attribute("doOtherStuffOnPrePersistToo", "PrePersist", named! {})
    // @ODM\PostPersist

        .method("doStuffOnPostPersist", |_, _| {

        Ok(Value::Null)
    })
        .method_attribute("doStuffOnPostPersist", "PostPersist", named! {})
        .static_method("loadMetadata", |a| {
        let metadata = param(a, 0);
        metadata.call("setInheritanceType", args![CLASS_METADATA_INHERITANCE_TYPE_NONE])?;
        metadata.call("setCollection", args!["cms_users"])?;
        metadata.call("addLifecycleCallback", args!["doStuffOnPrePersist", "prePersist"])?;
        metadata.call("addLifecycleCallback", args!["doOtherStuffOnPrePersistToo", "prePersist"])?;
        metadata.call("addLifecycleCallback", args!["doStuffOnPostPersist", "postPersist"])?;
        metadata.call("setDiscriminatorField", args![array! { "fieldName" => "discr" }])?;
        metadata.call("setDiscriminatorMap", args![array! { "default" => ABSTRACT_MAPPING_DRIVER_USER }])?;
        metadata.call("setDefaultDiscriminatorValue", args!["default"])?;
        metadata.call("mapField", args![array! { "id" => true, "fieldName" => "id" }])?;
        metadata.call("mapField", args![array! { "fieldName" => "version", "type" => "int", "version" => true }])?;
        metadata.call("mapField", args![array! { "fieldName" => "lock", "type" => "int", "lock" => true }])?;
        metadata.call("mapField", args![array! { "fieldName" => "name", "name" => "username", "type" => "string" }])?;
        metadata.call("mapField", args![array! { "fieldName" => "email", "type" => "string" }])?;
        metadata.call("mapField", args![array! { "fieldName" => "mysqlProfileId", "type" => "integer" }])?;
        metadata.call("mapOneReference", args![array! { "fieldName" => "address", "targetDocument" => ADDRESS, "cascade" => array!["remove"] }])?;
        metadata.call("mapManyReference", args![array! { "fieldName" => "phonenumbers", "targetDocument" => PHONENUMBER, "collectionClass" => PHONENUMBER_COLLECTION, "cascade" => array!["persist"], "discriminatorField" => "discr", "discriminatorMap" => array! { "home" => HOME_PHONENUMBER, "work" => WORK_PHONENUMBER }, "defaultDiscriminatorValue" => "home" }])?;
        metadata.call("mapManyReference", args![array! { "fieldName" => "morePhoneNumbers", "name" => "more_phone_numbers", "targetDocument" => PHONENUMBER, "collectionClass" => PHONENUMBER_COLLECTION }])?;
        metadata.call("mapManyReference", args![array! { "fieldName" => "groups", "targetDocument" => GROUP, "cascade" => array!["remove", "persist", "refresh", "merge", "detach"] }])?;
        metadata.call("mapOneEmbedded", args![array! { "fieldName" => "embeddedPhonenumber", "name" => "embedded_phone_number" }])?;
        metadata.call("mapManyEmbedded", args![array! { "fieldName" => "otherPhonenumbers", "targetDocument" => PHONENUMBER, "discriminatorField" => "discr", "discriminatorMap" => array! { "home" => HOME_PHONENUMBER, "work" => WORK_PHONENUMBER }, "defaultDiscriminatorValue" => "home" }])?;
        metadata.call("addIndex", args![array! { "username" => "desc" }, array! { "unique" => true }])?;
        metadata.call("addIndex", args![array! { "email" => "desc" }, array! { "unique" => true }])?;
        metadata.call("addIndex", args![array! { "mysqlProfileId" => "desc" }, array! { "unique" => true }])?;
        metadata.call("addIndex", args![array! { "createdAt" => "asc" }, array! { "expireAfterSeconds" => 3600 }])?;
        metadata.call("setShardKey", args![array! { "name" => "asc" }, array! { "unique" => true, "numInitialChunks" => 4096 }])?;
        Ok(Value::Null)
    })
        .declare();
    class(PHONENUMBER_COLLECTION)
        .extends(ARRAY_COLLECTION)
        .declare();
    class(HOME_PHONENUMBER).declare();
    class(WORK_PHONENUMBER).declare();
    class(ADDRESS).declare();
    class(GROUP).declare();
    class(PHONENUMBER).declare();
    class(INVALID_MAPPING_DOCUMENT)
        .property(property("id"))
        .declare();

    // @ODM\File(chunkSizeBytes=12345)
    class(ABSTRACT_MAPPING_DRIVER_FILE)
        .attribute("File", named! { chunkSizeBytes: 12_345 })
        .property(property("id").attribute("Id", named! {}))
        .property(property("size").attribute("File\\Length", named! {}))
        .property(property("chunkSize").attribute("File\\ChunkSize", named! {}))
        .property(property("name").attribute("File\\Filename", named! {}))
        .property(property("metadata").attribute(
            "File\\Metadata",
            named! { targetDocument: ABSTRACT_MAPPING_DRIVER_FILE_METADATA },
        ))
        .property(property("uploadDate").attribute("File\\UploadDate", named! {}))
        .declare();
    class(ABSTRACT_MAPPING_DRIVER_FILE_METADATA)
        .property(property("contentType").attribute("Field", named! {}))
        .declare();

    // @ODM\File(repositoryClass=AbstractMappingDriverGridFSRepository::class)
    class(ABSTRACT_MAPPING_DRIVER_FILE_WITH_CUSTOM_REPOSITORY)
        .attribute(
            "File",
            named! { repositoryClass: ABSTRACT_MAPPING_DRIVER_GRID_FS_REPOSITORY },
        )
        .property(property("id").attribute("Id", named! {}))
        .declare();
    class(ABSTRACT_MAPPING_DRIVER_GRID_FS_REPOSITORY)
        .extends(DEFAULT_GRID_FS_REPOSITORY)
        .declare();

    // @ODM\MappedSuperclass
    class(ABSTRACT_MAPPING_DRIVER_SUPER_CLASS)
        .attribute("MappedSuperclass", named! {})
        .property(property("id").attribute("Id", named! {}))
        .property(
            property("override")
                .protected()
                .attribute("Field", named! { r#type: "string" }),
        )
        .declare();

    // @ODM\Document
    class(ABSTRACT_MAPPING_DRIVER_DUPLICATE_DATABASE_NAME)
        .extends(ABSTRACT_MAPPING_DRIVER_SUPER_CLASS)
        .attribute("Document", named! {})
        .property(property("override").attribute("Field", named! { r#type: "int" }))
        .property(property("foo").attribute("Field", named! { r#type: "string", name: "baz" }))
        .property(property("bar").attribute("Field", named! { r#type: "string", name: "baz" }))
        .declare();

    // @ODM\Document
    class(ABSTRACT_MAPPING_DRIVER_DUPLICATE_DATABASE_NAME_NOT_SAVED)
        .extends(ABSTRACT_MAPPING_DRIVER_SUPER_CLASS)
        .attribute("Document", named! {})
        .property(property("override").attribute("Field", named! { r#type: "int" }))
        .property(property("foo").attribute("Field", named! { r#type: "string", name: "baz" }))
        .property(property("bar").attribute(
            "Field",
            named! { r#type: "string", name: "baz", notSaved: true },
        ))
        .declare();

    // @ODM\View(rootClass=AbstractMappingDriverUser::class)
    class(ABSTRACT_MAPPING_DRIVER_VIEW_WITHOUT_REPOSITORY)
        .attribute("View", named! { rootClass: ABSTRACT_MAPPING_DRIVER_USER })
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();

    // @ODM\View(repositoryClass=DocumentRepository::class, rootClass=AbstractMappingDriverUser::class)
    class(ABSTRACT_MAPPING_DRIVER_VIEW_WITH_WRONG_REPOSITORY)
        .attribute("View", named! { repositoryClass: DOCUMENT_REPOSITORY, rootClass: ABSTRACT_MAPPING_DRIVER_USER })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .declare();

    // @ODM\View(repositoryClass=AbstractMappingDriverViewRepository::class)
    class(ABSTRACT_MAPPING_DRIVER_VIEW_WITHOUT_ROOT_CLASS)
        .attribute(
            "View",
            named! { repositoryClass: ABSTRACT_MAPPING_DRIVER_VIEW_REPOSITORY },
        )
        .property(property("id").attribute("Id", named! {}))
        .property(property("name").attribute("Field", named! { r#type: "string" }))
        .declare();

    // @ODM\View(repositoryClass=AbstractMappingDriverViewRepository::class, rootClass="Doctrine\ODM\MongoDB\LolNo")
    class(ABSTRACT_MAPPING_DRIVER_VIEW_WITH_NON_EXISTING_ROOT_CLASS)
        .attribute("View", named! { repositoryClass: ABSTRACT_MAPPING_DRIVER_VIEW_REPOSITORY, rootClass: "Doctrine\\ODM\\MongoDB\\LolNo" })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .declare();

    // @ODM\View(
    // repositoryClass=AbstractMappingDriverViewRepository::class,
    // rootClass=AbstractMappingDriverUser::class,
    // view="user_name",
    // )
    class(ABSTRACT_MAPPING_DRIVER_VIEW)
        .attribute("View", named! { repositoryClass: ABSTRACT_MAPPING_DRIVER_VIEW_REPOSITORY, rootClass: ABSTRACT_MAPPING_DRIVER_USER, view: "user_name" })
        .property(property("id")
            .attribute("Id", named! {}))
        .property(property("name")
            .attribute("Field", named! { r#type: "string" }))
        .declare();
    class(ABSTRACT_MAPPING_DRIVER_VIEW_REPOSITORY)
        .extends(DOCUMENT_REPOSITORY)
        .implements(VIEW_REPOSITORY)
        .method("createViewAggregation", |_, a| {
            let builder = param(a, 0);
            builder
                .call("project", &[])?
                .call("includeFields", args![array!["name"]])?;
            Ok(Value::Null)
        })
        .declare();

    // @ODM\Document(collection="cms_users", writeConcern=1, readOnly=true)
    // @ODM\TimeSeries(timeField="time", metaField="metadata", granularity=Granularity::Seconds, expireAfterSeconds=86400)
    class(ABSTRACT_MAPPING_DRIVER_TIME_SERIES_DOCUMENT_WITH_GRANULARITY)
        .attribute("Document", named! {})
        .attribute("TimeSeries", named! { timeField: "time", metaField: "metadata", granularity: enum_case(GRANULARITY, "Seconds"), expireAfterSeconds: 86_400 })
        .property(typed_property("id", "?string").default(Value::Null)
            .attribute("Id", named! {}))
        .property(typed_property("time", "DateTime")
            .attribute("Field", named! { r#type: "date" }))
        .property(typed_property("metadata", "string")
            .attribute("Field", named! {}))
        .property(typed_property("value", "int")
            .attribute("Field", named! { r#type: "int" }))
        .declare();

    // @ODM\Document(collection="cms_users", writeConcern=1, readOnly=true)
    // @ODM\TimeSeries(timeField="time", metaField="metadata", expireAfterSeconds=86400, bucketMaxSpanSeconds=10, bucketRoundingSeconds=15)
    class(ABSTRACT_MAPPING_DRIVER_TIME_SERIES_DOCUMENT_WITH_BUCKET)
        .attribute("Document", named! {})
        .attribute("TimeSeries", named! { timeField: "time", metaField: "metadata", expireAfterSeconds: 86_400, bucketMaxSpanSeconds: 10, bucketRoundingSeconds: 15 })
        .property(typed_property("id", "?string").default(Value::Null)
            .attribute("Id", named! {}))
        .property(typed_property("time", "DateTime")
            .attribute("Field", named! { r#type: "date" }))
        .property(typed_property("metadata", "string")
            .attribute("Field", named! {}))
        .property(typed_property("value", "int")
            .attribute("Field", named! { r#type: "int" }))
        .declare();
}

pub fn createMetadataDriverImpl(this: &Case, _: &[Value]) -> R {
    this.call("loadDriver", &[])
}

pub fn testLoadMapping(this: &Case, _: &[Value]) -> R {
    this.dm()
        .call("getClassMetadata", args![ABSTRACT_MAPPING_DRIVER_USER])
}

pub fn testDocumentCollectionNameAndInheritance(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_equals("cms_users", class_value.call("getCollection", &[])?);
    assert_equals(
        CLASS_METADATA_INHERITANCE_TYPE_NONE,
        class_value.get("inheritanceType")?,
    );

    Ok(class_value.clone())
}

pub fn testDocumentMarkedAsReadOnly(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    assert_true(class_value.get("isReadOnly")?);

    class_value;
    return Ok(());
    Ok(())
}

pub fn testDocumentLevelReadPreference(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    assert_equals("primaryPreferred", class_value.get("readPreference")?);
    assert_equals(
        array![
            array! { "dc" => "east" },
            array! { "dc" => "west" },
            array![]
        ],
        class_value.get("readPreferenceTags")?,
    );

    class_value;
    return Ok(());
    Ok(())
}

pub fn testDocumentLevelWriteConcern(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_same(1, class_value.call("getWriteConcern", &[])?);

    Ok(class_value.clone())
}

pub fn testFieldMappings(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_count(15, class_value.get("fieldMappings")?);
    assert_true(isset(|| {
        Ok(class_value.get("fieldMappings")?.at("identifier")?)
    }));
    assert_true(isset(|| {
        Ok(class_value.get("fieldMappings")?.at("version")?)
    }));
    assert_true(isset(|| {
        Ok(class_value.get("fieldMappings")?.at("lock")?)
    }));
    assert_true(isset(|| {
        Ok(class_value.get("fieldMappings")?.at("name")?)
    }));
    assert_true(isset(|| {
        Ok(class_value.get("fieldMappings")?.at("email")?)
    }));
    assert_true(isset(|| {
        Ok(class_value.get("fieldMappings")?.at("roles")?)
    }));
    assert_true(isset(|| {
        Ok(class_value.get("fieldMappings")?.at("embedding")?)
    }));

    Ok(class_value.clone())
}

pub fn testAssociationMappings(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    assert_count(6, class_value.get("associationMappings")?);
    assert_true(isset(|| {
        Ok(class_value.get("associationMappings")?.at("address")?)
    }));
    assert_true(isset(|| {
        Ok(class_value.get("associationMappings")?.at("phonenumbers")?)
    }));
    assert_true(isset(|| {
        Ok(class_value.get("associationMappings")?.at("groups")?)
    }));
    assert_true(isset(|| {
        Ok(class_value
            .get("associationMappings")?
            .at("morePhoneNumbers")?)
    }));
    assert_true(isset(|| {
        Ok(class_value
            .get("associationMappings")?
            .at("embeddedPhonenumber")?)
    }));
    assert_true(isset(|| {
        Ok(class_value
            .get("associationMappings")?
            .at("otherPhonenumbers")?)
    }));
    Ok(())
}

pub fn testGetAssociationTargetClass(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    assert_equals(
        ADDRESS,
        class_value.call("getAssociationTargetClass", args!["address"])?,
    );
    assert_equals(
        GROUP,
        class_value.call("getAssociationTargetClass", args!["groups"])?,
    );
    assert_null(class_value.call("getAssociationTargetClass", args!["phonenumbers"])?);
    assert_equals(
        PHONENUMBER,
        class_value.call("getAssociationTargetClass", args!["morePhoneNumbers"])?,
    );
    assert_equals(
        PHONENUMBER,
        class_value.call("getAssociationTargetClass", args!["embeddedPhonenumber"])?,
    );
    assert_null(class_value.call("getAssociationTargetClass", args!["otherPhonenumbers"])?);
    Ok(())
}

pub fn testGetAssociationTargetClassThrowsExceptionWhenEmpty(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    expect_exception(INVALID_ARGUMENT_EXCEPTION).thrown_by(|| {
        class_value.call("getAssociationTargetClass", args!["invalid_association"])?;
        Ok(())
    })?;
    Ok(())
}

pub fn testStringFieldMappings(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    assert_equals(
        "string",
        class_value.get("fieldMappings")?.at("name")?.at("type")?,
    );

    class_value;
    return Ok(());
    Ok(())
}

pub fn testIdentifier(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_equals("identifier", class_value.get("identifier")?);

    Ok(class_value.clone())
}

pub fn testFieldTypeFromReflection(this: &Case, _: &[Value]) -> R<()> {
    let class_value = this.dm().call("getClassMetadata", args![USER_TYPED])?;

    assert_same(TYPE_ID, class_value.call("getTypeOfField", args!["id"])?);
    assert_same(
        TYPE_STRING,
        class_value.call("getTypeOfField", args!["username"])?,
    );
    assert_same(
        TYPE_DATE,
        class_value.call("getTypeOfField", args!["dateTime"])?,
    );
    assert_same(
        TYPE_DATE_IMMUTABLE,
        class_value.call("getTypeOfField", args!["dateTimeImmutable"])?,
    );
    assert_same(
        TYPE_HASH,
        class_value.call("getTypeOfField", args!["array"])?,
    );
    assert_same(
        TYPE_BOOL,
        class_value.call("getTypeOfField", args!["boolean"])?,
    );
    assert_same(
        TYPE_FLOAT,
        class_value.call("getTypeOfField", args!["float"])?,
    );

    assert_same(
        CUSTOM_COLLECTION,
        class_value.call("getAssociationCollectionClass", args!["embedMany"])?,
    );
    assert_same(
        CUSTOM_COLLECTION,
        class_value.call("getAssociationCollectionClass", args!["referenceMany"])?,
    );
    Ok(())
}

pub fn testVersionFieldMappings(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    assert_equals(
        "int",
        class_value
            .get("fieldMappings")?
            .at("version")?
            .at("type")?,
    );
    assert_not_empty(
        class_value
            .get("fieldMappings")?
            .at("version")?
            .at("version")?,
    );

    class_value;
    return Ok(());
    Ok(())
}

pub fn testLockFieldMappings(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    assert_equals(
        "int",
        class_value.get("fieldMappings")?.at("lock")?.at("type")?,
    );
    assert_not_empty(class_value.get("fieldMappings")?.at("lock")?.at("lock")?);

    class_value;
    return Ok(());
    Ok(())
}

pub fn testAssocations(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_count(15, class_value.get("fieldMappings")?);

    Ok(class_value.clone())
}

pub fn testOwningOneToOneAssociation(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_true(isset(|| {
        Ok(class_value.get("fieldMappings")?.at("address")?)
    }));
    assert_is_array(class_value.get("fieldMappings")?.at("address")?);

    // Check cascading
    assert_true(
        class_value
            .get("fieldMappings")?
            .at("address")?
            .at("isCascadeRemove")?,
    );
    assert_false(
        class_value
            .get("fieldMappings")?
            .at("address")?
            .at("isCascadePersist")?,
    );
    assert_false(
        class_value
            .get("fieldMappings")?
            .at("address")?
            .at("isCascadeRefresh")?,
    );
    assert_false(
        class_value
            .get("fieldMappings")?
            .at("address")?
            .at("isCascadeDetach")?,
    );
    assert_false(
        class_value
            .get("fieldMappings")?
            .at("address")?
            .at("isCascadeMerge")?,
    );

    Ok(class_value.clone())
}

pub fn testLifecycleCallbacks(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    let expected_lifecycle_callbacks = array! { "prePersist" => array!["doStuffOnPrePersist", "doOtherStuffOnPrePersistToo"], "postPersist" => array!["doStuffOnPostPersist"] };

    assert_equals(
        &expected_lifecycle_callbacks,
        class_value.get("lifecycleCallbacks")?,
    );

    Ok(class_value.clone())
}

pub fn testCustomFieldName(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_equals(
        "name",
        class_value
            .get("fieldMappings")?
            .at("name")?
            .at("fieldName")?,
    );
    assert_equals(
        "username",
        class_value.get("fieldMappings")?.at("name")?.at("name")?,
    );

    Ok(class_value.clone())
}

pub fn testCustomReferenceFieldName(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_equals(
        "morePhoneNumbers",
        class_value
            .get("fieldMappings")?
            .at("morePhoneNumbers")?
            .at("fieldName")?,
    );
    assert_equals(
        "more_phone_numbers",
        class_value
            .get("fieldMappings")?
            .at("morePhoneNumbers")?
            .at("name")?,
    );

    Ok(class_value.clone())
}

pub fn testCustomEmbedFieldName(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_equals(
        "embeddedPhonenumber",
        class_value
            .get("fieldMappings")?
            .at("embeddedPhonenumber")?
            .at("fieldName")?,
    );
    assert_equals(
        "embedded_phone_number",
        class_value
            .get("fieldMappings")?
            .at("embeddedPhonenumber")?
            .at("name")?,
    );

    Ok(class_value.clone())
}

pub fn testDiscriminator(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_equals("discr", class_value.get("discriminatorField")?);
    assert_equals(
        array! { "default" => ABSTRACT_MAPPING_DRIVER_USER },
        class_value.get("discriminatorMap")?,
    );
    assert_equals("default", class_value.get("defaultDiscriminatorValue")?);

    Ok(class_value.clone())
}

pub fn testEmbedDiscriminator(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    assert_true(isset(|| {
        Ok(class_value
            .get("fieldMappings")?
            .at("otherPhonenumbers")?
            .at("discriminatorField")?)
    }));
    assert_true(isset(|| {
        Ok(class_value
            .get("fieldMappings")?
            .at("otherPhonenumbers")?
            .at("discriminatorMap")?)
    }));
    assert_true(isset(|| {
        Ok(class_value
            .get("fieldMappings")?
            .at("otherPhonenumbers")?
            .at("defaultDiscriminatorValue")?)
    }));
    assert_equals(
        "discr",
        class_value
            .get("fieldMappings")?
            .at("otherPhonenumbers")?
            .at("discriminatorField")?,
    );
    assert_equals(
        array! { "home" => HOME_PHONENUMBER, "work" => WORK_PHONENUMBER },
        class_value
            .get("fieldMappings")?
            .at("otherPhonenumbers")?
            .at("discriminatorMap")?,
    );
    assert_equals(
        "home",
        class_value
            .get("fieldMappings")?
            .at("otherPhonenumbers")?
            .at("defaultDiscriminatorValue")?,
    );

    Ok(class_value.clone())
}

pub fn testReferenceDiscriminator(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    assert_true(isset(|| {
        Ok(class_value
            .get("fieldMappings")?
            .at("phonenumbers")?
            .at("discriminatorField")?)
    }));
    assert_true(isset(|| {
        Ok(class_value
            .get("fieldMappings")?
            .at("phonenumbers")?
            .at("discriminatorMap")?)
    }));
    assert_true(isset(|| {
        Ok(class_value
            .get("fieldMappings")?
            .at("phonenumbers")?
            .at("defaultDiscriminatorValue")?)
    }));
    assert_equals(
        "discr",
        class_value
            .get("fieldMappings")?
            .at("phonenumbers")?
            .at("discriminatorField")?,
    );
    assert_equals(
        array! { "home" => HOME_PHONENUMBER, "work" => WORK_PHONENUMBER },
        class_value
            .get("fieldMappings")?
            .at("phonenumbers")?
            .at("discriminatorMap")?,
    );
    assert_equals(
        "home",
        class_value
            .get("fieldMappings")?
            .at("phonenumbers")?
            .at("defaultDiscriminatorValue")?,
    );

    class_value;
    return Ok(());
    Ok(())
}

pub fn testIndexes(_: &Case, a: &[Value]) -> R {
    let class_value = param(a, 0);
    let mut indexes = class_value.get("indexes")?;

    // Sort indexes by their first fieldname. This is necessary since the
    // index registration order may differ among drivers.
    assert_true(usort(
        &mut indexes,
        closure(|a| {
            let a_value = param(a, 0);
            let b = param(a, 1);
            strcmp(args![
                key_of(args![a_value.at("keys")?])?,
                key_of(args![b.at("keys")?])?
            ])
        }),
    )?);

    assert_true(isset(|| Ok(indexes.at(0)?.at("keys")?.at("createdAt")?)));
    assert_equals(1, indexes.at(0)?.at("keys")?.at("createdAt")?);
    assert_not_empty(indexes.at(0)?.at("options")?);
    assert_true(isset(|| {
        Ok(indexes.at(0)?.at("options")?.at("expireAfterSeconds")?)
    }));
    assert_same(
        3600,
        indexes.at(0)?.at("options")?.at("expireAfterSeconds")?,
    );

    assert_true(isset(|| Ok(indexes.at(1)?.at("keys")?.at("email")?)));
    assert_equals(-1, indexes.at(1)?.at("keys")?.at("email")?);
    assert_not_empty(indexes.at(1)?.at("options")?);
    assert_true(isset(|| Ok(indexes.at(1)?.at("options")?.at("unique")?)));
    assert_equals(true, indexes.at(1)?.at("options")?.at("unique")?);

    assert_true(isset(|| Ok(indexes.at(2)?.at("keys")?.at("lock")?)));
    assert_equals(1, indexes.at(2)?.at("keys")?.at("lock")?);
    assert_not_empty(indexes.at(2)?.at("options")?);
    assert_true(isset(|| {
        Ok(indexes
            .at(2)?
            .at("options")?
            .at("partialFilterExpression")?)
    }));
    assert_same(
        array! { "version" => array! { "$gt" => 1 }, "discr" => array! { "$eq" => "default" } },
        indexes
            .at(2)?
            .at("options")?
            .at("partialFilterExpression")?,
    );

    assert_true(isset(|| {
        Ok(indexes.at(3)?.at("keys")?.at("mysqlProfileId")?)
    }));
    assert_equals(-1, indexes.at(3)?.at("keys")?.at("mysqlProfileId")?);
    assert_not_empty(indexes.at(3)?.at("options")?);
    assert_true(isset(|| Ok(indexes.at(3)?.at("options")?.at("unique")?)));
    assert_equals(true, indexes.at(3)?.at("options")?.at("unique")?);

    assert_true(isset(|| Ok(indexes.at(4)?.at("keys")?.at("username")?)));
    assert_equals(-1, indexes.at(4)?.at("keys")?.at("username")?);
    assert_true(isset(|| Ok(indexes.at(4)?.at("options")?.at("unique")?)));
    assert_equals(true, indexes.at(4)?.at("options")?.at("unique")?);

    Ok(class_value.clone())
}

pub fn testSearchIndexes(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    let expected_indexes = array![
        array! { "name" => "default", "type" => "search", "definition" => array! { "mappings" => array! { "dynamic" => true }, "analyzer" => "lucene.standard", "searchAnalyzer" => "lucene.standard", "storedSource" => true } },
        array! { "name" => "usernameAndPhoneNumbers", "type" => "search", "definition" => array! { "mappings" => array! { "fields" => array! { "username" => array![array! { "type" => "string", "multi" => array! { "english" => array! { "type" => "string", "analyzer" => "lucene.english" }, "french" => array! { "type" => "string", "analyzer" => "lucene.french" } } }, array! { "type" => "autocomplete" }], "embedded_phone_number" => array! { "type" => "embeddedDocuments", "dynamic" => true } } }, "storedSource" => array! { "include" => array!["username"] }, "synonyms" => array![array! { "name" => "mySynonyms", "analyzer" => "lucene.english", "source" => array! { "collection" => "synonyms" } }] } },
        array! { "type" => "vectorSearch", "name" => "embeddingIndex", "definition" => array! { "fields" => array![array! { "type" => "vector", "path" => "embedding", "numDimensions" => 1536, "similarity" => "euclidean", "quantization" => "scalar", "hnswOptions" => array! { "maxEdges" => 16, "numEdgeCandidates" => 200 } }, array! { "type" => "filter", "path" => "name" }, array! { "type" => "filter", "path" => "email" }] } },
        array! { "type" => "vectorSearch", "name" => "autoEmbedIndex", "definition" => array! { "fields" => array![array! { "type" => "autoEmbed", "path" => "content", "modality" => "text", "model" => "voyage-4" }, array! { "type" => "filter", "path" => "name" }] } }
    ];

    assert_equals(
        &expected_indexes,
        class_value.call("getSearchIndexes", &[])?,
    );
    Ok(())
}

pub fn testShardKey(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    let shard_key = class_value.call("getShardKey", &[])?;

    assert_true(isset(|| Ok(shard_key.at("keys")?.at("name")?)));
    assert_equals(1, shard_key.at("keys")?.at("name")?);

    assert_true(isset(|| Ok(shard_key.at("options")?.at("unique")?)));
    assert_true(shard_key.at("options")?.at("unique")?);
    assert_true(isset(|| {
        Ok(shard_key.at("options")?.at("numInitialChunks")?)
    }));
    assert_equals(4096, shard_key.at("options")?.at("numInitialChunks")?);
    Ok(())
}

pub fn testStoreEmptyArray(_: &Case, a: &[Value]) -> R<()> {
    let class_value = param(a, 0);
    let reference_mapping = class_value.call("getFieldMapping", args!["phonenumbers"])?;
    let embedded_mapping = class_value.call("getFieldMapping", args!["otherPhonenumbers"])?;

    assert_false(reference_mapping.at("storeEmptyArray")?);
    assert_false(embedded_mapping.at("storeEmptyArray")?);
    Ok(())
}

pub fn testGridFSMapping(this: &Case, _: &[Value]) -> R<()> {
    let class_value = this
        .dm()
        .call("getClassMetadata", args![ABSTRACT_MAPPING_DRIVER_FILE])?;

    assert_true(class_value.get("isFile")?);
    assert_same(12_345, class_value.call("getChunkSizeBytes", &[])?);
    assert_null(class_value.get("customRepositoryClassName")?);

    base::assertArraySubset(
        this,
        args![
            array! { "name" => "_id", "type" => "id" },
            class_value.call("getFieldMapping", args!["id"])?,
            true
        ],
    )?;

    base::assertArraySubset(
        this,
        args![
            array! { "name" => "length", "type" => "int", "notSaved" => true },
            class_value.call("getFieldMapping", args!["size"])?,
            true
        ],
    )?;

    base::assertArraySubset(
        this,
        args![
            array! { "name" => "chunkSize", "type" => "int", "notSaved" => true },
            class_value.call("getFieldMapping", args!["chunkSize"])?,
            true
        ],
    )?;

    base::assertArraySubset(
        this,
        args![
            array! { "name" => "filename", "type" => "string", "notSaved" => true },
            class_value.call("getFieldMapping", args!["name"])?,
            true
        ],
    )?;

    base::assertArraySubset(
        this,
        args![
            array! { "name" => "uploadDate", "type" => "date", "notSaved" => true },
            class_value.call("getFieldMapping", args!["uploadDate"])?,
            true
        ],
    )?;

    base::assertArraySubset(
        this,
        args![
            array! { "name" => "metadata", "type" => "one", "embedded" => true, "targetDocument" => ABSTRACT_MAPPING_DRIVER_FILE_METADATA },
            class_value.call("getFieldMapping", args!["metadata"])?,
            true
        ],
    )?;
    Ok(())
}

pub fn testGridFSMappingWithCustomRepository(this: &Case, _: &[Value]) -> R<()> {
    let class_value = this.dm().call(
        "getClassMetadata",
        args![ABSTRACT_MAPPING_DRIVER_FILE_WITH_CUSTOM_REPOSITORY],
    )?;

    assert_true(class_value.get("isFile")?);
    assert_same(
        ABSTRACT_MAPPING_DRIVER_GRID_FS_REPOSITORY,
        class_value.get("customRepositoryClassName")?,
    );
    Ok(())
}

pub fn testDuplicateDatabaseNameInMappingCauseErrors(this: &Case, _: &[Value]) -> R<()> {
    expect_exception(MAPPING_EXCEPTION).message(format!("Field \"bar\" in class \"Doctrine\\ODM\\MongoDB\\Tests\\Mapping\\AbstractMappingDriverDuplicateDatabaseName\" is mapped to field \"baz\" in the database, but that name is already in use by field \"foo\".")).thrown_by(|| {
        this.dm().call("getClassMetadata", args![ABSTRACT_MAPPING_DRIVER_DUPLICATE_DATABASE_NAME])?;
        Ok(())
    })?;
    Ok(())
}

pub fn testDuplicateDatabaseNameWithNotSavedDoesNotThrowExeption(
    this: &Case,
    _: &[Value],
) -> R<()> {
    let metadata = this.dm().call(
        "getClassMetadata",
        args![ABSTRACT_MAPPING_DRIVER_DUPLICATE_DATABASE_NAME_NOT_SAVED],
    )?;

    assert_true(metadata.call("hasField", args!["foo"])?);
    assert_true(metadata.call("hasField", args!["bar"])?);
    assert_true(metadata.get("fieldMappings")?.at("bar")?.at("notSaved")?);
    Ok(())
}

pub fn testViewWithoutRepository(this: &Case, _: &[Value]) -> R<()> {
    expect_exception(MAPPING_EXCEPTION).message(sprintf(args![r#"Invalid repository class "%s" for mapped class "%s". It must be an instance of "%s"."#, DOCUMENT_REPOSITORY, ABSTRACT_MAPPING_DRIVER_VIEW_WITHOUT_REPOSITORY, VIEW_REPOSITORY])?).thrown_by(|| {
this.dm().call("getRepository", args![ABSTRACT_MAPPING_DRIVER_VIEW_WITHOUT_REPOSITORY])?;
Ok(())
})?;
    Ok(())
}

pub fn testViewWithWrongRepository(this: &Case, _: &[Value]) -> R<()> {
    expect_exception(MAPPING_EXCEPTION).message(sprintf(args![r#"Invalid repository class "%s" for mapped class "%s". It must be an instance of "%s"."#, DOCUMENT_REPOSITORY, ABSTRACT_MAPPING_DRIVER_VIEW_WITH_WRONG_REPOSITORY, VIEW_REPOSITORY])?).thrown_by(|| {
this.dm().call("getRepository", args![ABSTRACT_MAPPING_DRIVER_VIEW_WITH_WRONG_REPOSITORY])?;
Ok(())
})?;
    Ok(())
}

pub fn testViewWithoutRootClass(this: &Case, _: &[Value]) -> R<()> {
    expect_exception(MAPPING_EXCEPTION)
        .message(sprintf(args![
            r#"Class "%s" mapped as view without must have a root class."#,
            ABSTRACT_MAPPING_DRIVER_VIEW_WITHOUT_ROOT_CLASS
        ])?)
        .thrown_by(|| {
            this.dm().call(
                "getClassMetadata",
                args![ABSTRACT_MAPPING_DRIVER_VIEW_WITHOUT_ROOT_CLASS],
            )?;
            Ok(())
        })?;
    Ok(())
}

pub fn testViewWithNonExistingRootClass(this: &Case, _: &[Value]) -> R<()> {
    expect_exception(MAPPING_EXCEPTION)
        .message(sprintf(args![
            r#"Root class "%s" for view "%s" could not be found."#,
            "Doctrine\\ODM\\MongoDB\\LolNo",
            ABSTRACT_MAPPING_DRIVER_VIEW_WITH_NON_EXISTING_ROOT_CLASS
        ])?)
        .thrown_by(|| {
            this.dm().call(
                "getClassMetadata",
                args![ABSTRACT_MAPPING_DRIVER_VIEW_WITH_NON_EXISTING_ROOT_CLASS],
            )?;
            Ok(())
        })?;
    Ok(())
}

pub fn testView(this: &Case, _: &[Value]) -> R<()> {
    let metadata = this
        .dm()
        .call("getClassMetadata", args![ABSTRACT_MAPPING_DRIVER_VIEW])?;

    assert_equals("user_name", metadata.call("getCollection", &[])?);
    assert_equals(
        CLASS_METADATA_INHERITANCE_TYPE_NONE,
        metadata.get("inheritanceType")?,
    );

    assert_equals("id", metadata.get("identifier")?);

    base::assertArraySubset(
        this,
        args![
            array! { "fieldName" => "id", "id" => true, "name" => "_id", "type" => "id", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false },
            metadata.get("fieldMappings")?.at("id")?
        ],
    )?;

    base::assertArraySubset(
        this,
        args![
            array! { "fieldName" => "name", "name" => "name", "type" => "string", "isCascadeDetach" => false, "isCascadeMerge" => false, "isCascadePersist" => false, "isCascadeRefresh" => false, "isCascadeRemove" => false, "isInverseSide" => false, "isOwningSide" => true, "nullable" => false, "strategy" => CLASS_METADATA_STORAGE_STRATEGY_SET },
            metadata.get("fieldMappings")?.at("name")?
        ],
    )?;
    Ok(())
}

pub fn testEnumType(this: &Case, _: &[Value]) -> R<()> {
    let metadata = this.dm().call("getClassMetadata", args![CARD])?;

    assert_same(
        SUIT,
        metadata.get("fieldMappings")?.at("suit")?.at("enumType")?,
    );
    assert_same(
        "string",
        metadata.get("fieldMappings")?.at("suit")?.at("type")?,
    );
    assert_false(metadata.get("fieldMappings")?.at("suit")?.at("nullable")?);
    assert_instance_of(
        ENUM_PROPERTY_ACCESSOR,
        metadata.get("propertyAccessors")?.at("suit")?,
    );

    assert_same(
        SUIT,
        metadata
            .get("fieldMappings")?
            .at("nullableSuit")?
            .at("enumType")?,
    );
    assert_same(
        "string",
        metadata
            .get("fieldMappings")?
            .at("nullableSuit")?
            .at("type")?,
    );
    assert_true(
        metadata
            .get("fieldMappings")?
            .at("nullableSuit")?
            .at("nullable")?,
    );
    assert_instance_of(
        ENUM_PROPERTY_ACCESSOR,
        metadata.get("propertyAccessors")?.at("nullableSuit")?,
    );
    Ok(())
}

pub fn testTimeSeriesDocumentWithGranularity(this: &Case, _: &[Value]) -> R<()> {
    let metadata = this.dm().call(
        "getClassMetadata",
        args![ABSTRACT_MAPPING_DRIVER_TIME_SERIES_DOCUMENT_WITH_GRANULARITY],
    )?;

    assert_instance_of(TIME_SERIES, metadata.get("timeSeriesOptions")?);

    // Compare using arrays as the object can be an instance of the Attribute or the child Annotation class
    assert_equals(
        cast_array(new(
            TIME_SERIES,
            args![
                "time",
                "metadata",
                enum_case(GRANULARITY, "Seconds"),
                86_400
            ],
        )?),
        cast_array(metadata.get("timeSeriesOptions")?),
    );
    Ok(())
}

pub fn testTimeSeriesDocumentWithBucket(this: &Case, _: &[Value]) -> R<()> {
    let metadata = this.dm().call(
        "getClassMetadata",
        args![ABSTRACT_MAPPING_DRIVER_TIME_SERIES_DOCUMENT_WITH_BUCKET],
    )?;

    assert_instance_of(TIME_SERIES, metadata.get("timeSeriesOptions")?);
    assert_equals(
        cast_array(new(
            TIME_SERIES,
            args!["time", "metadata", Value::Null, 86_400, 10, 15],
        )?),
        cast_array(metadata.get("timeSeriesOptions")?),
    );
    Ok(())
}
