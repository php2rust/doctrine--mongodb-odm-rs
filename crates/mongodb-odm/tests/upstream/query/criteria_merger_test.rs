//! Upstream: doctrine/mongodb-odm tests/Tests/Query/CriteriaMergerTest.php

use crate::php::*;

const CRITERIA_MERGER: &str = "Doctrine\\ODM\\MongoDB\\Query\\CriteriaMerger";

const TEST: TestClass = TestClass {
    name: "Doctrine\\ODM\\MongoDB\\Tests\\Query\\CriteriaMergerTest",
    ..TestClass::PLAIN
};

#[test]
fn testMerge() {
    run_with(&TEST, "testMerge", &[provideMerge], |_, a| {
        let args_value = param(a, 0);
        let merged = param(a, 1);
        assert_same(
            &merged,
            call_user_func_array(args![
                array![new(CRITERIA_MERGER, &[])?, "merge"],
                args_value
            ])?,
        );
        Ok(())
    });
}

fn provideMerge(_: &Case, _: &[Value]) -> R {
    Ok(
        array! { "no args" => array![array![], array![]], "one arg returned as-is" => array![array![array! { "x" => 1 }], array! { "x" => 1 }], "empty criteria arrays are ignored" => array![array![array! { "x" => 1 }, array![]], array! { "x" => 1 }], "two identical args" => array![array![array! { "x" => 1 }, array! { "x" => 1 }], array! { "$and" => array![array! { "x" => 1 }, array! { "x" => 1 }] }], "two different args" => array![array![array! { "x" => 1 }, array! { "y" => 1 }], array! { "$and" => array![array! { "x" => 1 }, array! { "y" => 1 }] }], "two conflicting args" => array![array![array! { "x" => 1 }, array! { "x" => 2 }], array! { "$and" => array![array! { "x" => 1 }, array! { "x" => 2 }] }], "existing $and criteria gets nested" => array![array![array! { "$and" => array![array! { "x" => 1 }] }, array! { "x" => 1 }], array! { "$and" => array![array! { "$and" => array![array! { "x" => 1 }] }, array! { "x" => 1 }] }] },
    )
}
