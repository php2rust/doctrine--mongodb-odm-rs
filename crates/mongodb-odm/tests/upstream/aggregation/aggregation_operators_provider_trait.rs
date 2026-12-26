//! Upstream: doctrine/mongodb-odm tests/Tests/Aggregation/AggregationOperatorsProviderTrait.php

use crate::php::*;

const EXPR: &str = "Doctrine\\ODM\\MongoDB\\Aggregation\\Expr";
const CLASS_METADATA: &str = "Doctrine\\ODM\\MongoDB\\Mapping\\ClassMetadata";
const USER: &str = "Documents\\User";
const CLOSURE: &str = "Closure";
const INVALID_ARGUMENT_EXCEPTION: &str = "InvalidArgumentException";

pub fn provideAccumulatorExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("avg", array! { "expected" => array! { "$avg" => array!["$field1", "$field2"] }, "operator" => "avg", "args" => array!["$field1", "$field2"] });

    yielded.pair("max", array! { "expected" => array! { "$max" => array!["$field1", "$field2"] }, "operator" => "max", "args" => array!["$field1", "$field2"] });

    yielded.pair("min", array! { "expected" => array! { "$min" => array!["$field1", "$field2"] }, "operator" => "min", "args" => array!["$field1", "$field2"] });

    yielded.pair("stdDevPop", array! { "expected" => array! { "$stdDevPop" => array!["$field1", "$field2"] }, "operator" => "stdDevPop", "args" => array!["$field1", "$field2"] });

    yielded.pair("stdDevSamp", array! { "expected" => array! { "$stdDevSamp" => array!["$field1", "$field2"] }, "operator" => "stdDevSamp", "args" => array!["$field1", "$field2"] });

    yielded.pair("sum", array! { "expected" => array! { "$sum" => array!["$field1", "$field2"] }, "operator" => "sum", "args" => array!["$field1", "$field2"] });
    Ok(yielded.finish())
}

pub fn provideArithmeticExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("abs", array! { "expected" => array! { "$abs" => "$field" }, "operator" => "abs", "args" => array!["$field"] });

    yielded.pair("addWithTwoArgs", array! { "expected" => array! { "$add" => array![5, "$field"] }, "operator" => "add", "args" => array![5, "$field"] });

    yielded.pair("addWithMultipleArgs", array! { "expected" => array! { "$add" => array![5, "$field", "$otherField", 4.99] }, "operator" => "add", "args" => array![5, "$field", "$otherField", 4.99] });

    yielded.pair("ceil", array! { "expected" => array! { "$ceil" => "$field" }, "operator" => "ceil", "args" => array!["$field"] });

    yielded.pair("divide", array! { "expected" => array! { "$divide" => array!["$field", 5] }, "operator" => "divide", "args" => array!["$field", 5] });

    yielded.pair("exp", array! { "expected" => array! { "$exp" => "$field" }, "operator" => "exp", "args" => array!["$field"] });

    yielded.pair("floor", array! { "expected" => array! { "$floor" => "$field" }, "operator" => "floor", "args" => array!["$field"] });

    yielded.pair("ln", array! { "expected" => array! { "$ln" => "$field" }, "operator" => "ln", "args" => array!["$field"] });

    yielded.pair("log", array! { "expected" => array! { "$log" => array!["$field", "$base"] }, "operator" => "log", "args" => array!["$field", "$base"] });

    yielded.pair("log10", array! { "expected" => array! { "$log10" => "$field" }, "operator" => "log10", "args" => array!["$field"] });

    yielded.pair("mod", array! { "expected" => array! { "$mod" => array!["$field", 5] }, "operator" => "mod", "args" => array!["$field", 5] });

    yielded.pair("multiplyWithTwoArgs", array! { "expected" => array! { "$multiply" => array!["$field", 5] }, "operator" => "multiply", "args" => array!["$field", 5] });

    yielded.pair("multiplyWithMultipleArgs", array! { "expected" => array! { "$multiply" => array!["$field", 5, "$otherField"] }, "operator" => "multiply", "args" => array!["$field", 5, "$otherField"] });

    yielded.pair("multiply", array! { "expected" => array! { "$multiply" => array!["$field", 5] }, "operator" => "multiply", "args" => array!["$field", 5] });

    yielded.pair("pow", array! { "expected" => array! { "$pow" => array!["$number", "$exponent"] }, "operator" => "pow", "args" => array!["$number", "$exponent"] });

    yielded.pair("round", array! { "expected" => array! { "$round" => array!["$number", "$place"] }, "operator" => "round", "args" => array!["$number", "$place"] });

    yielded.pair("sortArray", array! { "expected" => array! { "$sortArray" => array! { "input" => "$field", "sortBy" => array! { "foo" => 1 } } }, "operator" => "sortArray", "args" => array!["$field", array! { "foo" => 1 }] });

    yielded.pair("sqrt", array! { "expected" => array! { "$sqrt" => "$field" }, "operator" => "sqrt", "args" => array!["$field"] });

    yielded.pair("subtract", array! { "expected" => array! { "$subtract" => array!["$field", "$otherField"] }, "operator" => "subtract", "args" => array!["$field", "$otherField"] });

    yielded.pair("trunc", array! { "expected" => array! { "$trunc" => "$field" }, "operator" => "trunc", "args" => array!["$field"] });
    Ok(yielded.finish())
}

pub fn provideArrayExpressionOperators(this: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("arrayElemAt", array! { "expected" => array! { "$arrayElemAt" => array!["$array", "$index"] }, "operator" => "arrayElemAt", "args" => array!["$array", "$index"] });

    yielded.pair("arrayToObject", array! { "expected" => array! { "$arrayToObject" => array![array!["item", "abc123"], array!["qty", 25]] }, "operator" => "arrayToObject", "args" => array![array![array!["item", "abc123"], array!["qty", 25]]] });

    yielded.pair("concatArraysWithTwoArgs", array! { "expected" => array! { "$concatArrays" => array![array![1, 2, 3], "$array1"] }, "operator" => "concatArrays", "args" => array![array![1, 2, 3], "$array1"] });

    yielded.pair("concatArraysWithMultipleArgs", array! { "expected" => array! { "$concatArrays" => array![array![1, 2, 3], "$array1", "$array2", array![4, 5, 6]] }, "operator" => "concatArrays", "args" => array![array![1, 2, 3], "$array1", "$array2", array![4, 5, 6]] });

    yielded.pair("filter", array! { "expected" => array! { "$filter" => array! { "input" => "$array", "as" => "$as", "cond" => "$cond" } }, "operator" => "filter", "args" => array!["$array", "$as", "$cond"] });

    yielded.pair("first", array! { "expected" => array! { "$first" => "$array" }, "operator" => "first", "args" => array!["$array"] });

    yielded.pair("firstN", array! { "expected" => array! { "$firstN" => array! { "input" => "$array", "n" => "$n" } }, "operator" => "firstN", "args" => array!["$array", "$n"] });

    yielded.pair("in", array! { "expected" => array! { "$in" => array!["$field", "$otherField"] }, "operator" => "in", "args" => array!["$field", "$otherField"] });

    yielded.pair("indexOfArrayWithoutStartOrEnd", array! { "expected" => array! { "$indexOfArray" => array!["$field", "$otherField"] }, "operator" => "indexOfArray", "args" => array!["$field", "$otherField"] });

    yielded.pair("indexOfArrayWithoutStartWithEnd", array! { "expected" => array! { "$indexOfArray" => array!["$field", "$otherField"] }, "operator" => "indexOfArray", "args" => array!["$field", "$otherField", Value::Null, "$end"] });

    yielded.pair("indexOfArrayWithStart", array! { "expected" => array! { "$indexOfArray" => array!["$field", "$otherField", "$start"] }, "operator" => "indexOfArray", "args" => array!["$field", "$otherField", "$start"] });

    yielded.pair("indexOfArrayWithStartAndEnd", array! { "expected" => array! { "$indexOfArray" => array!["$field", "$otherField", "$start", "$end"] }, "operator" => "indexOfArray", "args" => array!["$field", "$otherField", "$start", "$end"] });

    yielded.pair("last", array! { "expected" => array! { "$last" => "$array" }, "operator" => "last", "args" => array!["$array"] });

    yielded.pair("lastN", array! { "expected" => array! { "$lastN" => array! { "input" => "$array", "n" => "$n" } }, "operator" => "lastN", "args" => array!["$array", "$n"] });

    yielded.pair("map", array! { "expected" => array! { "$map" => array! { "input" => "$quizzes", "as" => "grade", "in" => array! { "$add" => array!["$$grade", 2] } } }, "operator" => "map", "args" => closure(|a| {
        let expr = param(a, 0);
        Ok(array!["$quizzes", "grade", expr.call("add", args!["$$grade", 2])?])
    }) });

    yielded.pair("maxN", array! { "expected" => array! { "$maxN" => array! { "input" => "$array", "n" => "$n" } }, "operator" => "maxN", "args" => array!["$array", "$n"] });

    yielded.pair("minN", array! { "expected" => array! { "$minN" => array! { "input" => "$array", "n" => "$n" } }, "operator" => "minN", "args" => array!["$array", "$n"] });

    yielded.pair("rangeWithoutStep", array! { "expected" => array! { "$range" => array!["$start", "$end"] }, "operator" => "range", "args" => array!["$start", "$end"] });

    yielded.pair("rangeWithStep", array! { "expected" => array! { "$range" => array!["$start", "$end", 5] }, "operator" => "range", "args" => array!["$start", "$end", 5] });

    yielded.pair("reduce", array! { "expected" => array! { "$reduce" => array! { "input" => "$array", "initialValue" => array! { "sum" => 0, "product" => 1 }, "in" => array! { "$add" => array!["$$value.sum", "$$this"], "$multiply" => array!["$$value.product", "$$this"] } } }, "operator" => "reduce", "args" => closure(|a| {
        let expr = param(a, 0);
        Ok(array!["$array", array! { "sum" => 0, "product" => 1 }, expr.call("add", args!["$$value.sum", "$$this"])?.call("multiply", args!["$$value.product", "$$this"])?])
    }) });

    yielded.pair("reverseArray", array! { "expected" => array! { "$reverseArray" => "$array" }, "operator" => "reverseArray", "args" => array!["$array"] });

    yielded.pair("size", array! { "expected" => array! { "$size" => "$field" }, "operator" => "size", "args" => array!["$field"] });

    yielded.pair("sliceWithoutPosition", array! { "expected" => array! { "$slice" => array!["$array", "$n"] }, "operator" => "slice", "args" => array!["$array", "$n"] });

    yielded.pair("sliceWithPosition", array! { "expected" => array! { "$slice" => array!["$array", "$position", "$n"] }, "operator" => "slice", "args" => array!["$array", "$n", "$position"] });

    yielded.pair("zipWithoutExtraFields", array! { "expected" => array! { "$zip" => array! { "inputs" => array!["$array1", "$array2"] } }, "operator" => "zip", "args" => array![array!["$array1", "$array2"]] });

    yielded.pair("zipWithUseLongestLengthWithoutDefault", array! { "expected" => array! { "$zip" => array! { "inputs" => array!["$array1", "$array2"], "useLongestLength" => true } }, "operator" => "zip", "args" => array![array!["$array1", "$array2"], true] });

    yielded.pair("zipWithUseLongestLengthAndDefault", array! { "expected" => array! { "$zip" => array! { "inputs" => array!["$array1", "$array2"], "useLongestLength" => true, "defaults" => array!["a", "b"] } }, "operator" => "zip", "args" => array![array!["$array1", "$array2"], true, array!["a", "b"]] });
    Ok(yielded.finish())
}

pub fn provideBooleanExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("and", array! { "expected" => array! { "$and" => array!["$field", "$otherField"] }, "operator" => "and", "args" => array!["$field", "$otherField"] });

    yielded.pair("or", array! { "expected" => array! { "$or" => array!["$field", "$otherField"] }, "operator" => "or", "args" => array!["$field", "$otherField"] });

    yielded.pair("not", array! { "expected" => array! { "$not" => "$field" }, "operator" => "not", "args" => array!["$field"] });
    Ok(yielded.finish())
}

pub fn provideComparisonExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("cmp", array! { "expected" => array! { "$cmp" => array!["$field", "$otherField"] }, "operator" => "cmp", "args" => array!["$field", "$otherField"] });

    yielded.pair("eq", array! { "expected" => array! { "$eq" => array!["$field", "$otherField"] }, "operator" => "eq", "args" => array!["$field", "$otherField"] });

    yielded.pair("gt", array! { "expected" => array! { "$gt" => array!["$field", "$otherField"] }, "operator" => "gt", "args" => array!["$field", "$otherField"] });

    yielded.pair("gte", array! { "expected" => array! { "$gte" => array!["$field", "$otherField"] }, "operator" => "gte", "args" => array!["$field", "$otherField"] });

    yielded.pair("lt", array! { "expected" => array! { "$lt" => array!["$field", "$otherField"] }, "operator" => "lt", "args" => array!["$field", "$otherField"] });

    yielded.pair("lte", array! { "expected" => array! { "$lte" => array!["$field", "$otherField"] }, "operator" => "lte", "args" => array!["$field", "$otherField"] });

    yielded.pair("ne", array! { "expected" => array! { "$ne" => array!["$field", 5] }, "operator" => "ne", "args" => array!["$field", 5] });
    Ok(yielded.finish())
}

pub fn provideConditionalExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("cond", array! { "expected" => array! { "$cond" => array! { "if" => array! { "$gte" => array!["$field", 5] }, "then" => "$field", "else" => "$otherField" } }, "operator" => "cond", "args" => closure(|a| {
        let expr = param(a, 0);
        Ok(array![expr.call("gte", args!["$field", 5])?, "$field", "$otherField"])
    }) });

    yielded.pair("ifNull", array! { "expected" => array! { "$ifNull" => array!["$field", "$otherField"] }, "operator" => "ifNull", "args" => array!["$field", "$otherField"] });
    Ok(yielded.finish())
}

pub fn provideCustomExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("accumulatorWithRequiredArgs", array! { "expected" => array! { "$accumulator" => array! { "init" => "function() { return 0; }", "accumulate" => "function(state, value) { return state + value; }", "accumulateArgs" => array!["$value"], "merge" => "function(state1, state2) { return state1 + state2; }", "lang" => "js" } }, "operator" => "accumulator", "args" => array!["function() { return 0; }", "function(state, value) { return state + value; }", array!["$value"], "function(state1, state2) { return state1 + state2; }"] });

    yielded.pair("accumulatorWithAllArgs", array! { "expected" => array! { "$accumulator" => array! { "init" => "function(initial) { return initial; }", "initArgs" => array![1], "accumulate" => "function(state, value) { return state + value; }", "accumulateArgs" => array!["$value"], "merge" => "function(state1, state2) { return state1 + state2; }", "finalize" => "function(state) { return state; }", "lang" => "js" } }, "operator" => "accumulator", "args" => array!["function(initial) { return initial; }", "function(state, value) { return state + value; }", array!["$value"], "function(state1, state2) { return state1 + state2; }", array![1], "function(state) { return state; }"] });

    yielded.pair("function", array! { "expected" => array! { "$function" => array! { "body" => "function(value) { return value; }", "args" => array!["$field"], "lang" => "js" } }, "operator" => "function", "args" => array!["function(value) { return value; }", array!["$field"]] });
    Ok(yielded.finish())
}

pub fn provideDataSizeExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("binarySize", array! { "expected" => array! { "$binarySize" => "$field" }, "operator" => "binarySize", "args" => array!["$field"] });

    yielded.pair("bsonSize", array! { "expected" => array! { "$bsonSize" => "$field" }, "operator" => "bsonSize", "args" => array!["$field"] });
    Ok(yielded.finish())
}

pub fn provideDateExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("dateAdd", array! { "expected" => array! { "$dateAdd" => array! { "startDate" => "$dateField", "unit" => "day", "amount" => 1 } }, "operator" => "dateAdd", "args" => array!["$dateField", "day", 1] });

    yielded.pair("dateAddWithTimezone", array! { "expected" => array! { "$dateAdd" => array! { "startDate" => "$dateField", "unit" => "day", "amount" => 1, "timezone" => "$timezone" } }, "operator" => "dateAdd", "args" => array!["$dateField", "day", 1, "$timezone"] });

    yielded.pair("dateDiff", array! { "expected" => array! { "$dateDiff" => array! { "startDate" => "$dateField", "endDate" => "$otherDateField", "unit" => "day" } }, "operator" => "dateDiff", "args" => array!["$dateField", "$otherDateField", "day"] });

    yielded.pair("dateDiffWithTimezone", array! { "expected" => array! { "$dateDiff" => array! { "startDate" => "$dateField", "endDate" => "$otherDateField", "unit" => "day", "timezone" => "$timezone" } }, "operator" => "dateDiff", "args" => array!["$dateField", "$otherDateField", "day", "$timezone"] });

    yielded.pair("dateDiffWithTimezoneAndStartOfWeek", array! { "expected" => array! { "$dateDiff" => array! { "startDate" => "$dateField", "endDate" => "$otherDateField", "unit" => "day", "timezone" => "$timezone", "startOfWeek" => "$startOfWeek" } }, "operator" => "dateDiff", "args" => array!["$dateField", "$otherDateField", "day", "$timezone", "$startOfWeek"] });

    yielded.pair("dateFromPartsYearOnly", array! { "expected" => array! { "$dateFromParts" => array! { "year" => 2019 } }, "operator" => "dateFromParts", "args" => array![2019] });

    yielded.pair("dateFromPartsWithMonth", array! { "expected" => array! { "$dateFromParts" => array! { "year" => 2019, "month" => 3 } }, "operator" => "dateFromParts", "args" => array![2019, Value::Null, 3] });

    yielded.pair("dateFromPartsWithDay", array! { "expected" => array! { "$dateFromParts" => array! { "year" => 2019, "month" => 3, "day" => 14 } }, "operator" => "dateFromParts", "args" => array![2019, Value::Null, 3, Value::Null, 14] });

    yielded.pair("dateFromPartsWithHour", array! { "expected" => array! { "$dateFromParts" => array! { "year" => 2019, "month" => 3, "day" => 14, "hour" => 10 } }, "operator" => "dateFromParts", "args" => array![2019, Value::Null, 3, Value::Null, 14, Value::Null, 10] });

    yielded.pair("dateFromPartsWithMinute", array! { "expected" => array! { "$dateFromParts" => array! { "year" => 2019, "month" => 3, "day" => 14, "hour" => 10, "minute" => 13 } }, "operator" => "dateFromParts", "args" => array![2019, Value::Null, 3, Value::Null, 14, Value::Null, 10, 13] });

    yielded.pair("dateFromPartsWithSecond", array! { "expected" => array! { "$dateFromParts" => array! { "year" => 2019, "month" => 3, "day" => 14, "hour" => 10, "minute" => 13, "second" => 27 } }, "operator" => "dateFromParts", "args" => array![2019, Value::Null, 3, Value::Null, 14, Value::Null, 10, 13, 27] });

    yielded.pair("dateFromPartsWithMillisecond", array! { "expected" => array! { "$dateFromParts" => array! { "year" => 2019, "month" => 3, "day" => 14, "hour" => 10, "minute" => 13, "second" => 27, "millisecond" => 123 } }, "operator" => "dateFromParts", "args" => array![2019, Value::Null, 3, Value::Null, 14, Value::Null, 10, 13, 27, 123] });

    yielded.pair("dateFromPartsWithTimezone", array! { "expected" => array! { "$dateFromParts" => array! { "year" => 2019, "month" => 3, "day" => 14, "hour" => 10, "minute" => 13, "second" => 27, "millisecond" => 123, "timezone" => "$timezone" } }, "operator" => "dateFromParts", "args" => array![2019, Value::Null, 3, Value::Null, 14, Value::Null, 10, 13, 27, 123, "$timezone"] });

    yielded.pair("dateFromPartsIsoWeekYearOnly", array! { "expected" => array! { "$dateFromParts" => array! { "isoWeekYear" => 2020 } }, "operator" => "dateFromParts", "args" => array![Value::Null, 2020] });

    yielded.pair("dateFromPartsWithIsoWeek", array! { "expected" => array! { "$dateFromParts" => array! { "isoWeekYear" => 2020, "isoWeek" => 5 } }, "operator" => "dateFromParts", "args" => array![Value::Null, 2020, Value::Null, 5] });

    yielded.pair("dateFromPartsWithIsoDayOfWeek", array! { "expected" => array! { "$dateFromParts" => array! { "isoWeekYear" => 2020, "isoWeek" => 5, "isoDayOfWeek" => 7 } }, "operator" => "dateFromParts", "args" => array![Value::Null, 2020, Value::Null, 5, Value::Null, 7] });

    yielded.pair("dateFromString", array! { "expected" => array! { "$dateFromString" => array! { "dateString" => "2019-14-03" } }, "operator" => "dateFromString", "args" => array!["2019-14-03"] });

    yielded.pair("dateFromStringWithFormat", array! { "expected" => array! { "$dateFromString" => array! { "dateString" => "2019-14-03", "format" => "%Y-%m-%d" } }, "operator" => "dateFromString", "args" => array!["2019-14-03", "%Y-%m-%d"] });

    yielded.pair("dateFromStringWithTimezone", array! { "expected" => array! { "$dateFromString" => array! { "dateString" => "2019-14-03", "format" => "%Y-%m-%d", "timezone" => "$timezone" } }, "operator" => "dateFromString", "args" => array!["2019-14-03", "%Y-%m-%d", "$timezone"] });

    yielded.pair("dateFromStringWithOnError", array! { "expected" => array! { "$dateFromString" => array! { "dateString" => "2019-14-03", "format" => "%Y-%m-%d", "timezone" => "$timezone", "onError" => "$defaultDate" } }, "operator" => "dateFromString", "args" => array!["2019-14-03", "%Y-%m-%d", "$timezone", "$defaultDate"] });

    yielded.pair("dateFromStringWithOnNull", array! { "expected" => array! { "$dateFromString" => array! { "dateString" => "2019-14-03", "format" => "%Y-%m-%d", "timezone" => "$timezone", "onError" => "$defaultDate", "onNull" => "$defaultDate" } }, "operator" => "dateFromString", "args" => array!["2019-14-03", "%Y-%m-%d", "$timezone", "$defaultDate", "$defaultDate"] });

    yielded.pair("dateSubtract", array! { "expected" => array! { "$dateSubtract" => array! { "startDate" => "$dateField", "unit" => "day", "amount" => 1 } }, "operator" => "dateSubtract", "args" => array!["$dateField", "day", 1] });

    yielded.pair("dateSubtractWithTimezone", array! { "expected" => array! { "$dateSubtract" => array! { "startDate" => "$dateField", "unit" => "day", "amount" => 1, "timezone" => "$timezone" } }, "operator" => "dateSubtract", "args" => array!["$dateField", "day", 1, "$timezone"] });

    yielded.pair("dateToParts", array! { "expected" => array! { "$dateToParts" => array! { "date" => "$dateField" } }, "operator" => "dateToParts", "args" => array!["$dateField"] });

    yielded.pair("dateToPartsWithTimezone", array! { "expected" => array! { "$dateToParts" => array! { "date" => "$dateField", "timezone" => "$timezone" } }, "operator" => "dateToParts", "args" => array!["$dateField", "$timezone"] });

    yielded.pair("dateToPartsWithIso8601", array! { "expected" => array! { "$dateToParts" => array! { "date" => "$dateField", "timezone" => "$timezone", "iso8601" => true } }, "operator" => "dateToParts", "args" => array!["$dateField", "$timezone", true] });

    yielded.pair("dateToString", array! { "expected" => array! { "$dateToString" => array! { "date" => "$dateField", "format" => "%Y-%m-%d" } }, "operator" => "dateToString", "args" => array!["%Y-%m-%d", "$dateField"] });

    yielded.pair("dateToStringWithTimezone", array! { "expected" => array! { "$dateToString" => array! { "date" => "$dateField", "format" => "%Y-%m-%d", "timezone" => "$timezone" } }, "operator" => "dateToString", "args" => array!["%Y-%m-%d", "$dateField", "$timezone"] });

    yielded.pair("dateToStringWithOnNull", array! { "expected" => array! { "$dateToString" => array! { "date" => "$dateField", "format" => "%Y-%m-%d", "timezone" => "$timezone", "onNull" => "$defaultDate" } }, "operator" => "dateToString", "args" => array!["%Y-%m-%d", "$dateField", "$timezone", "$defaultDate"] });

    yielded.pair("dateTrunc", array! { "expected" => array! { "$dateTrunc" => array! { "date" => "$dateField", "unit" => "day" } }, "operator" => "dateTrunc", "args" => array!["$dateField", "day"] });

    yielded.pair("dateTruncWithBinSize", array! { "expected" => array! { "$dateTrunc" => array! { "date" => "$dateField", "unit" => "day", "binSize" => 2 } }, "operator" => "dateTrunc", "args" => array!["$dateField", "day", 2] });

    yielded.pair("dateTruncWithTimezone", array! { "expected" => array! { "$dateTrunc" => array! { "date" => "$dateField", "unit" => "day", "binSize" => 2, "timezone" => "$timezone" } }, "operator" => "dateTrunc", "args" => array!["$dateField", "day", 2, "$timezone"] });

    yielded.pair("dateTruncWithStartOfWeek", array! { "expected" => array! { "$dateTrunc" => array! { "date" => "$dateField", "unit" => "day", "binSize" => 2, "timezone" => "$timezone", "startOfWeek" => "monday" } }, "operator" => "dateTrunc", "args" => array!["$dateField", "day", 2, "$timezone", "monday"] });

    yielded.pair("dayOfMonth", array! { "expected" => array! { "$dayOfMonth" => "$dateField" }, "operator" => "dayOfMonth", "args" => array!["$dateField"] });

    yielded.pair("dayOfWeek", array! { "expected" => array! { "$dayOfWeek" => "$dateField" }, "operator" => "dayOfWeek", "args" => array!["$dateField"] });

    yielded.pair("dayOfYear", array! { "expected" => array! { "$dayOfYear" => "$dateField" }, "operator" => "dayOfYear", "args" => array!["$dateField"] });

    yielded.pair("hour", array! { "expected" => array! { "$hour" => "$dateField" }, "operator" => "hour", "args" => array!["$dateField"] });

    yielded.pair("isoDayOfWeek", array! { "expected" => array! { "$isoDayOfWeek" => "$dateField" }, "operator" => "isoDayOfWeek", "args" => array!["$dateField"] });

    yielded.pair("isoWeek", array! { "expected" => array! { "$isoWeek" => "$dateField" }, "operator" => "isoWeek", "args" => array!["$dateField"] });

    yielded.pair("isoWeekYear", array! { "expected" => array! { "$isoWeekYear" => "$dateField" }, "operator" => "isoWeekYear", "args" => array!["$dateField"] });

    yielded.pair("millisecond", array! { "expected" => array! { "$millisecond" => "$dateField" }, "operator" => "millisecond", "args" => array!["$dateField"] });

    yielded.pair("minute", array! { "expected" => array! { "$minute" => "$dateField" }, "operator" => "minute", "args" => array!["$dateField"] });

    yielded.pair("month", array! { "expected" => array! { "$month" => "$dateField" }, "operator" => "month", "args" => array!["$dateField"] });

    yielded.pair("second", array! { "expected" => array! { "$second" => "$dateField" }, "operator" => "second", "args" => array!["$dateField"] });

    yielded.pair("week", array! { "expected" => array! { "$week" => "$dateField" }, "operator" => "week", "args" => array!["$dateField"] });

    yielded.pair("year", array! { "expected" => array! { "$year" => "$dateField" }, "operator" => "year", "args" => array!["$dateField"] });
    Ok(yielded.finish())
}

pub fn provideGroupAccumulatorExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("addToSet (group)", array! { "expected" => array! { "$addToSet" => "$field" }, "operator" => "addToSet", "args" => array!["$field"] });

    yielded.pair("avg (group)", array! { "expected" => array! { "$avg" => "$field" }, "operator" => "avg", "args" => array!["$field"] });

    yielded.pair("bottom (group)", array! { "expected" => array! { "$bottom" => array! { "output" => "$field", "sortBy" => array! { "foo" => 1 } } }, "operator" => "bottom", "args" => array!["$field", array! { "foo" => 1 }] });

    yielded.pair("bottomN (group)", array! { "expected" => array! { "$bottomN" => array! { "output" => "$field", "sortBy" => array! { "foo" => 1 }, "n" => 5 } }, "operator" => "bottomN", "args" => array!["$field", array! { "foo" => 1 }, 5] });

    yielded.pair("count (group)", array! { "expected" => array! { "$count" => array![] }, "operator" => "countDocuments", "args" => array![] });

    yielded.pair("first (group)", array! { "expected" => array! { "$first" => "$field" }, "operator" => "first", "args" => array!["$field"] });

    yielded.pair("firstN (group)", array! { "expected" => array! { "$firstN" => array! { "input" => "$field", "n" => 5 } }, "operator" => "firstN", "args" => array!["$field", 5] });

    yielded.pair("last (group)", array! { "expected" => array! { "$last" => "$field" }, "operator" => "last", "args" => array!["$field"] });

    yielded.pair("lastN (group)", array! { "expected" => array! { "$lastN" => array! { "input" => "$field", "n" => 5 } }, "operator" => "lastN", "args" => array!["$field", 5] });

    yielded.pair("max (group)", array! { "expected" => array! { "$max" => "$field" }, "operator" => "max", "args" => array!["$field"] });

    yielded.pair("maxN (group)", array! { "expected" => array! { "$maxN" => array! { "input" => "$field", "n" => 5 } }, "operator" => "maxN", "args" => array!["$field", 5] });

    yielded.pair("min (group)", array! { "expected" => array! { "$min" => "$field" }, "operator" => "min", "args" => array!["$field"] });

    yielded.pair("minN (group)", array! { "expected" => array! { "$minN" => array! { "input" => "$field", "n" => 5 } }, "operator" => "minN", "args" => array!["$field", 5] });

    yielded.pair("push (group)", array! { "expected" => array! { "$push" => "$field" }, "operator" => "push", "args" => array!["$field"] });

    yielded.pair("stdDevPop (group)", array! { "expected" => array! { "$stdDevPop" => "$field" }, "operator" => "stdDevPop", "args" => array!["$field"] });

    yielded.pair("stdDevSamp (group)", array! { "expected" => array! { "$stdDevSamp" => "$field" }, "operator" => "stdDevSamp", "args" => array!["$field"] });

    yielded.pair("sum (group)", array! { "expected" => array! { "$sum" => "$field" }, "operator" => "sum", "args" => array!["$field"] });

    yielded.pair("top (group)", array! { "expected" => array! { "$top" => array! { "output" => "$field", "sortBy" => array! { "foo" => 1 } } }, "operator" => "top", "args" => array!["$field", array! { "foo" => 1 }] });

    yielded.pair("topN (group)", array! { "expected" => array! { "$topN" => array! { "output" => "$field", "sortBy" => array! { "foo" => 1 }, "n" => 5 } }, "operator" => "topN", "args" => array!["$field", array! { "foo" => 1 }, 5] });
    Ok(yielded.finish())
}

pub fn provideMiscExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("let", array! { "expected" => array! { "$let" => array! { "vars" => array! { "total" => array! { "$add" => array!["$price", "$tax"] }, "discounted" => array! { "$cond" => array! { "if" => "$applyDiscount", "then" => 0.9, "else" => 1 } } }, "in" => array! { "$multiply" => array!["$$total", "$$discounted"] } } }, "operator" => "let", "args" => closure(|a| {
        let expr = param(a, 0);
        Ok(array![expr.call("expr", &[])?.call("field", args!["total"])?.call("add", args!["$price", "$tax"])?.call("field", args!["discounted"])?.call("cond", args!["$applyDiscount", 0.9, 1])?, expr.call("expr", &[])?.call("multiply", args!["$$total", "$$discounted"])?])
    }) });

    yielded.pair("literal", array! { "expected" => array! { "$literal" => "$field" }, "operator" => "literal", "args" => array!["$field"] });

    yielded.pair("meta", array! { "expected" => array! { "$meta" => "$field" }, "operator" => "meta", "args" => array!["$field"] });

    yielded.pair("rand", array! { "expected" => array! { "$rand" => array![] }, "operator" => "rand", "args" => array![] });

    yielded.pair("sampleRate", array! { "expected" => array! { "$sampleRate" => 0.5 }, "operator" => "sampleRate", "args" => array![0.5] });
    Ok(yielded.finish())
}

pub fn provideObjectExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("getField", array! { "expected" => array! { "$getField" => array! { "field" => "$field", "input" => "$obj" } }, "operator" => "getField", "args" => array!["$field", "$obj"] });

    yielded.pair("getFieldWithoutObject", array! { "expected" => array! { "$getField" => array! { "field" => "$field" } }, "operator" => "getField", "args" => array!["$field"] });

    yielded.pair("mergeObjectsWithTwoArgs", array! { "expected" => array! { "$mergeObjects" => array!["$obj1", "$obj2"] }, "operator" => "mergeObjects", "args" => array!["$obj1", "$obj2"] });

    yielded.pair("mergeObjectsWithMultipleArgs", array! { "expected" => array! { "$mergeObjects" => array!["$obj1", "$obj2", "$obj3"] }, "operator" => "mergeObjects", "args" => array!["$obj1", "$obj2", "$obj3"] });

    yielded.pair("objectToArray", array! { "expected" => array! { "$objectToArray" => array!["$obj"] }, "operator" => "objectToArray", "args" => array![array!["$obj"]] });

    yielded.pair("setField", array! { "expected" => array! { "$setField" => array! { "field" => "$field", "input" => "$obj", "value" => 5 } }, "operator" => "setField", "args" => array!["$field", "$obj", 5] });
    Ok(yielded.finish())
}

pub fn provideSetExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("allElementsTrue", array! { "expected" => array! { "$allElementsTrue" => "$field" }, "operator" => "allElementsTrue", "args" => array!["$field"] });

    yielded.pair("anyElementTrue", array! { "expected" => array! { "$anyElementTrue" => "$field" }, "operator" => "anyElementTrue", "args" => array!["$field"] });

    yielded.pair("setDifference", array! { "expected" => array! { "$setDifference" => array!["$field", "$otherField"] }, "operator" => "setDifference", "args" => array!["$field", "$otherField"] });

    yielded.pair("setEqualsWithTwoSets", array! { "expected" => array! { "$setEquals" => array!["$set1", "$set2"] }, "operator" => "setEquals", "args" => array!["$set1", "$set2"] });

    yielded.pair("setEqualsWithMultipleSets", array! { "expected" => array! { "$setEquals" => array!["$set1", "$set2", "$set3", "$set4"] }, "operator" => "setEquals", "args" => array!["$set1", "$set2", "$set3", "$set4"] });

    yielded.pair("setIntersectionWithTwoSets", array! { "expected" => array! { "$setIntersection" => array!["$set1", "$set2"] }, "operator" => "setIntersection", "args" => array!["$set1", "$set2"] });

    yielded.pair("setIntersectionWithMultipleSets", array! { "expected" => array! { "$setIntersection" => array!["$set1", "$set2", "$set3", "$set4"] }, "operator" => "setIntersection", "args" => array!["$set1", "$set2", "$set3", "$set4"] });

    yielded.pair("setIsSubset", array! { "expected" => array! { "$setIsSubset" => array!["$field", "$otherField"] }, "operator" => "setIsSubset", "args" => array!["$field", "$otherField"] });

    yielded.pair("setUnionWithTwoSets", array! { "expected" => array! { "$setUnion" => array!["$set1", "$set2"] }, "operator" => "setUnion", "args" => array!["$set1", "$set2"] });

    yielded.pair("setUnionWithMultipleSets", array! { "expected" => array! { "$setUnion" => array!["$set1", "$set2", "$set3", "$set4"] }, "operator" => "setUnion", "args" => array!["$set1", "$set2", "$set3", "$set4"] });
    Ok(yielded.finish())
}

pub fn provideStringExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("concatWithTwoArgs", array! { "expected" => array! { "$concat" => array!["foo", "$field"] }, "operator" => "concat", "args" => array!["foo", "$field"] });

    yielded.pair("concatWithMultipleArgs", array! { "expected" => array! { "$concat" => array!["foo", "$field", "$otherField", "bleh"] }, "operator" => "concat", "args" => array!["foo", "$field", "$otherField", "bleh"] });

    yielded.pair("indexOfBytesWithoutStartOrEnd", array! { "expected" => array! { "$indexOfBytes" => array!["$field", "$otherField"] }, "operator" => "indexOfBytes", "args" => array!["$field", "$otherField"] });

    yielded.pair("indexOfBytesWithoutStartWithEnd", array! { "expected" => array! { "$indexOfBytes" => array!["$field", "$otherField"] }, "operator" => "indexOfBytes", "args" => array!["$field", "$otherField", Value::Null, "$end"] });

    yielded.pair("indexOfBytesWithStart", array! { "expected" => array! { "$indexOfBytes" => array!["$field", "$otherField", "$start"] }, "operator" => "indexOfBytes", "args" => array!["$field", "$otherField", "$start"] });

    yielded.pair("indexOfBytesWithStartAndEnd", array! { "expected" => array! { "$indexOfBytes" => array!["$field", "$otherField", "$start", "$end"] }, "operator" => "indexOfBytes", "args" => array!["$field", "$otherField", "$start", "$end"] });

    yielded.pair("indexOfCPWithoutStartOrEnd", array! { "expected" => array! { "$indexOfCP" => array!["$field", "$otherField"] }, "operator" => "indexOfCP", "args" => array!["$field", "$otherField"] });

    yielded.pair("indexOfCPWithoutStartWithEnd", array! { "expected" => array! { "$indexOfCP" => array!["$field", "$otherField"] }, "operator" => "indexOfCP", "args" => array!["$field", "$otherField", Value::Null, "$end"] });

    yielded.pair("indexOfCPWithStart", array! { "expected" => array! { "$indexOfCP" => array!["$field", "$otherField", "$start"] }, "operator" => "indexOfCP", "args" => array!["$field", "$otherField", "$start"] });

    yielded.pair("indexOfCPWithStartAndEnd", array! { "expected" => array! { "$indexOfCP" => array!["$field", "$otherField", "$start", "$end"] }, "operator" => "indexOfCP", "args" => array!["$field", "$otherField", "$start", "$end"] });

    yielded.pair("ltrim", array! { "expected" => array! { "$ltrim" => array!["$input", "$chars"] }, "operator" => "ltrim", "args" => array!["$input", "$chars"] });

    yielded.pair("regexFind", array! { "expected" => array! { "$regexFind" => array! { "input" => "$input", "regex" => "$regex" } }, "operator" => "regexFind", "args" => array!["$input", "$regex"] });

    yielded.pair("regexFindWithOptions", array! { "expected" => array! { "$regexFind" => array! { "input" => "$input", "regex" => "$regex", "options" => "i" } }, "operator" => "regexFind", "args" => array!["$input", "$regex", "i"] });

    yielded.pair("regexFindAll", array! { "expected" => array! { "$regexFindAll" => array! { "input" => "$input", "regex" => "$regex" } }, "operator" => "regexFindAll", "args" => array!["$input", "$regex"] });

    yielded.pair("regexFindAllWithOptions", array! { "expected" => array! { "$regexFindAll" => array! { "input" => "$input", "regex" => "$regex", "options" => "i" } }, "operator" => "regexFindAll", "args" => array!["$input", "$regex", "i"] });

    yielded.pair("regexMatch", array! { "expected" => array! { "$regexMatch" => array! { "input" => "$input", "regex" => "$regex" } }, "operator" => "regexMatch", "args" => array!["$input", "$regex"] });

    yielded.pair("regexMatchWithOptions", array! { "expected" => array! { "$regexMatch" => array! { "input" => "$input", "regex" => "$regex", "options" => "i" } }, "operator" => "regexMatch", "args" => array!["$input", "$regex", "i"] });

    yielded.pair("replaceOne", array! { "expected" => array! { "$replaceOne" => array! { "input" => "$input", "find" => "$regex", "replacement" => "foo" } }, "operator" => "replaceOne", "args" => array!["$input", "$regex", "foo"] });

    yielded.pair("replaceAll", array! { "expected" => array! { "$replaceAll" => array! { "input" => "$input", "find" => "$regex", "replacement" => "foo" } }, "operator" => "replaceAll", "args" => array!["$input", "$regex", "foo"] });

    yielded.pair("rtrim", array! { "expected" => array! { "$rtrim" => array!["$input", "$chars"] }, "operator" => "rtrim", "args" => array!["$input", "$chars"] });

    yielded.pair("split", array! { "expected" => array! { "$split" => array!["$string", "$delimiter"] }, "operator" => "split", "args" => array!["$string", "$delimiter"] });

    yielded.pair("strcasecmp", array! { "expected" => array! { "$strcasecmp" => array!["$field", "$otherField"] }, "operator" => "strcasecmp", "args" => array!["$field", "$otherField"] });

    yielded.pair("strLenBytes", array! { "expected" => array! { "$strLenBytes" => "$field" }, "operator" => "strLenBytes", "args" => array!["$field"] });

    yielded.pair("strLenCP", array! { "expected" => array! { "$strLenCP" => "$field" }, "operator" => "strLenCP", "args" => array!["$field"] });

    yielded.pair("substr", array! { "expected" => array! { "$substr" => array!["$field", 0, "$length"] }, "operator" => "substr", "args" => array!["$field", 0, "$length"] });

    yielded.pair("substrBytes", array! { "expected" => array! { "$substrBytes" => array!["$field", 0, "$length"] }, "operator" => "substrBytes", "args" => array!["$field", 0, "$length"] });

    yielded.pair("substrCP", array! { "expected" => array! { "$substrCP" => array!["$field", 0, "$length"] }, "operator" => "substrCP", "args" => array!["$field", 0, "$length"] });

    yielded.pair("toLower", array! { "expected" => array! { "$toLower" => "$field" }, "operator" => "toLower", "args" => array!["$field"] });

    yielded.pair("toUpper", array! { "expected" => array! { "$toUpper" => "$field" }, "operator" => "toUpper", "args" => array!["$field"] });

    yielded.pair("trim", array! { "expected" => array! { "$trim" => array!["$input", "$chars"] }, "operator" => "trim", "args" => array!["$input", "$chars"] });
    Ok(yielded.finish())
}

pub fn provideTimestampExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("tsIncrement", array! { "expected" => array! { "$tsIncrement" => "$field" }, "operator" => "tsIncrement", "args" => array!["$field"] });

    yielded.pair("tsSecond", array! { "expected" => array! { "$tsSecond" => "$field" }, "operator" => "tsSecond", "args" => array!["$field"] });
    Ok(yielded.finish())
}

pub fn provideTrigonometryExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("sin", array! { "expected" => array! { "$sin" => "$field" }, "operator" => "sin", "args" => array!["$field"] });

    yielded.pair("cos", array! { "expected" => array! { "$cos" => "$field" }, "operator" => "cos", "args" => array!["$field"] });

    yielded.pair("tan", array! { "expected" => array! { "$tan" => "$field" }, "operator" => "tan", "args" => array!["$field"] });

    yielded.pair("asin", array! { "expected" => array! { "$asin" => "$field" }, "operator" => "asin", "args" => array!["$field"] });

    yielded.pair("acos", array! { "expected" => array! { "$acos" => "$field" }, "operator" => "acos", "args" => array!["$field"] });

    yielded.pair("atan", array! { "expected" => array! { "$atan" => "$field" }, "operator" => "atan", "args" => array!["$field"] });

    yielded.pair("atan2", array! { "expected" => array! { "$atan2" => array!["$expr1", "$expr2"] }, "operator" => "atan2", "args" => array!["$expr1", "$expr2"] });

    yielded.pair("sinh", array! { "expected" => array! { "$sinh" => "$field" }, "operator" => "sinh", "args" => array!["$field"] });

    yielded.pair("cosh", array! { "expected" => array! { "$cosh" => "$field" }, "operator" => "cosh", "args" => array!["$field"] });

    yielded.pair("tanh", array! { "expected" => array! { "$tanh" => "$field" }, "operator" => "tanh", "args" => array!["$field"] });

    yielded.pair("asinh", array! { "expected" => array! { "$asinh" => "$field" }, "operator" => "asinh", "args" => array!["$field"] });

    yielded.pair("acosh", array! { "expected" => array! { "$acosh" => "$field" }, "operator" => "acosh", "args" => array!["$field"] });

    yielded.pair("atanh", array! { "expected" => array! { "$atanh" => "$field" }, "operator" => "atanh", "args" => array!["$field"] });

    yielded.pair("degreesToRadians", array! { "expected" => array! { "$degreesToRadians" => "$field" }, "operator" => "degreesToRadians", "args" => array!["$field"] });

    yielded.pair("radiansToDegrees", array! { "expected" => array! { "$radiansToDegrees" => "$field" }, "operator" => "radiansToDegrees", "args" => array!["$field"] });
    Ok(yielded.finish())
}

pub fn provideTypeExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("isArray", array! { "expected" => array! { "$isArray" => "$field" }, "operator" => "isArray", "args" => array!["$field"] });

    yielded.pair("type", array! { "expected" => array! { "$type" => "$field" }, "operator" => "type", "args" => array!["$field"] });

    yielded.pair("convert", array! { "expected" => array! { "$convert" => array! { "input" => "$field", "to" => "$to" } }, "operator" => "convert", "args" => array!["$field", "$to", Value::Null, Value::Null] });

    yielded.pair("isNumber", array! { "expected" => array! { "$isNumber" => "$field" }, "operator" => "isNumber", "args" => array!["$field"] });

    yielded.pair("toBool", array! { "expected" => array! { "$toBool" => "$field" }, "operator" => "toBool", "args" => array!["$field"] });

    yielded.pair("toDate", array! { "expected" => array! { "$toDate" => "$field" }, "operator" => "toDate", "args" => array!["$field"] });

    yielded.pair("toDecimal", array! { "expected" => array! { "$toDecimal" => "$field" }, "operator" => "toDecimal", "args" => array!["$field"] });

    yielded.pair("toDouble", array! { "expected" => array! { "$toDouble" => "$field" }, "operator" => "toDouble", "args" => array!["$field"] });

    yielded.pair("toInt", array! { "expected" => array! { "$toInt" => "$field" }, "operator" => "toInt", "args" => array!["$field"] });

    yielded.pair("toLong", array! { "expected" => array! { "$toLong" => "$field" }, "operator" => "toLong", "args" => array!["$field"] });

    yielded.pair("toObjectId", array! { "expected" => array! { "$toObjectId" => "$field" }, "operator" => "toObjectId", "args" => array!["$field"] });

    yielded.pair("toString", array! { "expected" => array! { "$toString" => "$field" }, "operator" => "toString", "args" => array!["$field"] });
    Ok(yielded.finish())
}

pub fn provideWindowExpressionOperators(_: &Case, _: &[Value]) -> R {
    let mut yielded = Yielded::new();
    yielded.pair("covariancePop", array! { "expected" => array! { "$covariancePop" => array!["$field1", "$field2"] }, "operator" => "covariancePop", "args" => array!["$field1", "$field2"] });

    yielded.pair("covarianceSamp", array! { "expected" => array! { "$covarianceSamp" => array!["$field1", "$field2"] }, "operator" => "covarianceSamp", "args" => array!["$field1", "$field2"] });

    yielded.pair("denseRank", array! { "expected" => array! { "$denseRank" => array![] }, "operator" => "denseRank", "args" => array![] });

    yielded.pair("derivative", array! { "expected" => array! { "$derivative" => array! { "input" => "$field", "unit" => "second" } }, "operator" => "derivative", "args" => array!["$field", "second"] });

    yielded.pair("documentNumber", array! { "expected" => array! { "$documentNumber" => array![] }, "operator" => "documentNumber", "args" => array![] });

    yielded.pair("expMovingAvgWithN", array! { "expected" => array! { "$expMovingAvg" => array! { "input" => "$field", "N" => 5 } }, "operator" => "expMovingAvg", "args" => array!["$field", 5] });

    yielded.pair("expMovingAvgWithAlpha", array! { "expected" => array! { "$expMovingAvg" => array! { "input" => "$field", "alpha" => 0.5 } }, "operator" => "expMovingAvg", "args" => array!["$field", Value::Null, 0.5] });

    yielded.pair("integral", array! { "expected" => array! { "$integral" => array! { "input" => "$field", "unit" => "second" } }, "operator" => "integral", "args" => array!["$field", "second"] });

    yielded.pair("linearFill", array! { "expected" => array! { "$linearFill" => "$field" }, "operator" => "linearFill", "args" => array!["$field"] });

    yielded.pair("locf", array! { "expected" => array! { "$locf" => "$field" }, "operator" => "locf", "args" => array!["$field"] });

    yielded.pair("rank", array! { "expected" => array! { "$rank" => array![] }, "operator" => "rank", "args" => array![] });

    yielded.pair("shiftWithoutDefault", array! { "expected" => array! { "$shift" => array! { "output" => "$field", "by" => -1 } }, "operator" => "shift", "args" => array!["$field", -1] });

    yielded.pair("shiftWithDefault", array! { "expected" => array! { "$shift" => array! { "output" => "$field", "by" => -1, "default" => "$defaultField" } }, "operator" => "shift", "args" => array!["$field", -1, "$defaultField"] });
    Ok(yielded.finish())
}

pub fn createExpr(this: &Case, _: &[Value]) -> R {
    new(EXPR, args![this.dm(), new(CLASS_METADATA, args![USER])?])
}

pub fn resolveArgs(this: &Case, a: &[Value]) -> R {
    let args_value = param(a, 0);
    if is_array(args![args_value])?.is_truthy() {
        return Ok(args_value.clone());
    }

    if args_value.is(CLOSURE) {
        return args_value.invoke(args![createExpr(this, &[])?]);
    }

    return throw(new(
        INVALID_ARGUMENT_EXCEPTION,
        args!["Arguments for aggregation tests must be array or closure"],
    )?);
}
