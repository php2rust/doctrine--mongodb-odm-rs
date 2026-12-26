//! Upstream: doctrine/mongodb-odm tests/Tests/Mocks/ExceptionThrowingListenerMock.php

use crate::php::*;

const EXCEPTION_THROWING_LISTENER_MOCK: &str =
    "Doctrine\\ODM\\MongoDB\\Tests\\Mocks\\ExceptionThrowingListenerMock";
const EVENT_SUBSCRIBER: &str = "Doctrine\\Common\\EventSubscriber";
const EXCEPTION: &str = "Exception";

/// The classes of the file.
pub fn declare() {
    class(EXCEPTION_THROWING_LISTENER_MOCK)
        .implements(EVENT_SUBSCRIBER)
        .method("getSubscribedEvents", |_, _| Ok(array!["onFlush"]))
        .method("onFlush", |_, a| {
            let args_value = param(a, 0);
            return throw(new(EXCEPTION, args!["This should not happen"])?);
        })
        .declare();
}
