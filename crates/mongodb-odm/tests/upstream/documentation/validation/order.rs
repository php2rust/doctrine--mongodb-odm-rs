//! Upstream: doctrine/mongodb-odm tests/Documentation/Validation/Order.php

use crate::php::*;

const ORDER: &str = "Documentation\\Validation\\Order";
const CUSTOMER: &str = "Documentation\\Validation\\Customer";
const ORDER_LINE: &str = "Documentation\\Validation\\OrderLine";
const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";
const CUSTOMER_ORDER_LIMIT_EXCEEDED_EXCEPTION: &str =
    "Documentation\\Validation\\CustomerOrderLimitExceededException";

/// The classes of the file.
pub fn declare() {
    class(ORDER)
        .attribute("Document", named! {})
        .attribute("HasLifecycleCallbacks", named! {})
        .property(typed_property("id", "string").attribute("Id", named! {}))
        .property(
            typed_property("customer", "Documentation\\Validation\\Customer")
                .attribute("ReferenceOne", named! { targetDocument: CUSTOMER }),
        )
        .property(
            typed_property("orderLines", "Doctrine\\Common\\Collections\\Collection")
                .attribute("EmbedMany", named! { targetDocument: ORDER_LINE }),
        )
        .method("__construct", |this, a| {
            let customer = param(a, 0);
            let order_lines = param_or(a, 1, new(ARRAY_COLLECTION, &[])?);
            this.set("customer", &customer)?;
            this.set("orderLines", &order_lines)?;

            Ok(Value::Null)
        })
        // @throw CustomerOrderLimitExceededException
        .method("assertCustomerAllowedBuying", |this, _| {
            let order_limit = this.get("customer")?.get("orderLimit")?;

            let mut amount = 0.to_value();
            for (_, line) in this.get("orderLines")?.each()? {
                amount = ops::add(&amount.clone(), &line.get("amount")?)?;
            }

            if ops::compare(&amount.clone(), &order_limit.clone()).is_gt() {
                return throw(new(CUSTOMER_ORDER_LIMIT_EXCEEDED_EXCEPTION, &[])?);
            }
            Ok(Value::Null)
        })
        .method_attribute("assertCustomerAllowedBuying", "PreFlush", named! {})
        .declare();
}
