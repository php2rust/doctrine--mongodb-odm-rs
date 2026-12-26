//! Upstream: doctrine/mongodb-odm tests/Tests/Mocks/PreUpdateListenerMock.php

use crate::php::*;

const PRE_UPDATE_LISTENER_MOCK: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mocks\\PreUpdateListenerMock";
const EVENT_SUBSCRIBER: &str = "Doctrine\\Common\\EventSubscriber";

/// The classes of the file.
pub fn declare() {
    class(PRE_UPDATE_LISTENER_MOCK)
        .implements(EVENT_SUBSCRIBER)
        .method("getSubscribedEvents", |_, _| {
            Ok(array!["onFlush", "preUpdate"])
        })
        .method("onFlush", |_, a| {
            let args_value = param(a, 0);
            let uow = args_value
                .call("getDocumentManager", &[])?
                .call("getUnitOfWork", &[])?;
            for (_, document) in uow.call("getScheduledDocumentUpdates", &[])?.each()? {
                uow.call(
                    "clearDocumentChangeSet",
                    args![spl_object_id(args![document])?],
                )?;
            }
            Ok(Value::Null)
        })
        .method("preUpdate", |_, a| {
            let args_value = param(a, 0);
            return Ok(Value::Null);
        })
        .declare();
}
