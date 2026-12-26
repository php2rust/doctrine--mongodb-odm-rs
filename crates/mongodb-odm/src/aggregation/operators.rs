//! The aggregation operators: one table with the name, the operator and
//! the argument list of each, and the methods that build them.
//!
//! In PHP each group of operators is an interface, which `Expr` and the
//! stages with an expression implement by hand. Here they are traits whose
//! methods all end in [`Operate::operate`].
//!
//! Upstream: doctrine/mongodb-odm src/Aggregation/Operator/AccumulatorOperators.php src/Aggregation/Operator/ArithmeticOperators.php src/Aggregation/Operator/ArrayOperators.php src/Aggregation/Operator/BooleanOperators.php src/Aggregation/Operator/ComparisonOperators.php src/Aggregation/Operator/ConditionalOperators.php src/Aggregation/Operator/CustomOperators.php src/Aggregation/Operator/DataSizeOperators.php src/Aggregation/Operator/DateOperators.php src/Aggregation/Operator/GroupAccumulatorOperators.php src/Aggregation/Operator/MiscOperators.php src/Aggregation/Operator/ObjectOperators.php src/Aggregation/Operator/ProvidesGroupAccumulatorOperators.php src/Aggregation/Operator/ProvidesWindowOperators.php src/Aggregation/Operator/SetOperators.php src/Aggregation/Operator/StringOperators.php src/Aggregation/Operator/TimestampOperators.php src/Aggregation/Operator/TrigonometryOperators.php src/Aggregation/Operator/TypeOperators.php src/Aggregation/Operator/WindowOperators.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::arguments::{Arguments, IntoArguments};

/// A named argument of an operator: its name, the index of the argument
/// and what happens when it is `null`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Named {
    name: &'static str,
    index: usize,
    null: Null,
}

#[derive(Debug, Clone, Copy)]
enum Null {
    Keep,
    LeaveOut,
    JavaScript,
}

const fn required(name: &'static str, index: usize) -> Named {
    Named {
        name,
        index,
        null: Null::Keep,
    }
}

const fn optional(name: &'static str, index: usize) -> Named {
    Named {
        name,
        index,
        null: Null::LeaveOut,
    }
}

/// `$lang = 'js'`.
const fn language(index: usize) -> Named {
    Named {
        name: "lang",
        index,
        null: Null::JavaScript,
    }
}

/// How the arguments of a method become the argument of its operator.
#[derive(Debug, Clone, Copy)]
pub(super) enum Shape {
    /// No arguments: `[]`.
    Empty,
    /// The only argument.
    One,
    /// The list of all arguments.
    All,
    /// The only argument, or the list when there are more.
    OneOrAll,
    /// Two arguments, then `$start` and `$end` when they are not `null`.
    Positions,
    /// `$array, $n, $position`: the position goes before the number.
    Slice,
    /// An array with a key for each argument.
    Named(&'static [Named]),
}

impl Shape {
    fn argument(self, arguments: &[Value]) -> Value {
        let given = Arguments(arguments);
        let list = |values: Vec<Value>| Value::Array(PhpArray::list(values));
        match self {
            Self::Empty => list(Vec::new()),
            Self::One => given.value(0),
            Self::OneOrAll if arguments.len() == 1 => given.value(0),
            Self::All | Self::OneOrAll => list(arguments.to_vec()),
            Self::Positions => {
                let mut values = vec![given.value(0), given.value(1)];
                values.extend((2..4).map(|i| given.value(i)).take_while(|v| !v.is_null()));
                list(values)
            }
            Self::Slice if given.value(2).is_null() => list(vec![given.value(0), given.value(1)]),
            Self::Slice => list(vec![given.value(0), given.value(2), given.value(1)]),
            Self::Named(names) => {
                let mut array = PhpArray::new();
                for name in names {
                    let value = match (given.value(name.index), name.null) {
                        (Value::Null, Null::LeaveOut) => continue,
                        (Value::Null, Null::JavaScript) => "js".into(),
                        (value, _) => value,
                    };
                    array.insert(name.name, value);
                }
                Value::Array(array)
            }
        }
    }
}

/// Method, operator, arguments.
const OPERATORS: &[(&str, &str, Shape)] = &[
    ("abs", "$abs", Shape::One),
    (
        "accumulator",
        "$accumulator",
        Shape::Named(&[
            required("init", 0),
            optional("initArgs", 4),
            required("accumulate", 1),
            required("accumulateArgs", 2),
            required("merge", 3),
            optional("finalize", 5),
            language(6),
        ]),
    ),
    ("add", "$add", Shape::All),
    ("addToSet", "$addToSet", Shape::One),
    ("allElementsTrue", "$allElementsTrue", Shape::One),
    ("and", "$and", Shape::All),
    ("anyElementTrue", "$anyElementTrue", Shape::One),
    ("arrayElemAt", "$arrayElemAt", Shape::All),
    ("avg", "$avg", Shape::OneOrAll),
    ("binarySize", "$binarySize", Shape::One),
    (
        "bottom",
        "$bottom",
        Shape::Named(&[required("output", 0), required("sortBy", 1)]),
    ),
    (
        "bottomN",
        "$bottomN",
        Shape::Named(&[
            required("output", 0),
            required("sortBy", 1),
            required("n", 2),
        ]),
    ),
    ("bsonSize", "$bsonSize", Shape::One),
    ("ceil", "$ceil", Shape::One),
    ("cmp", "$cmp", Shape::All),
    ("concat", "$concat", Shape::All),
    ("concatArrays", "$concatArrays", Shape::All),
    (
        "cond",
        "$cond",
        Shape::Named(&[required("if", 0), required("then", 1), required("else", 2)]),
    ),
    ("countDocuments", "$count", Shape::Empty),
    ("covariancePop", "$covariancePop", Shape::All),
    ("covarianceSamp", "$covarianceSamp", Shape::All),
    (
        "dateAdd",
        "$dateAdd",
        Shape::Named(&[
            required("startDate", 0),
            required("unit", 1),
            required("amount", 2),
            optional("timezone", 3),
        ]),
    ),
    (
        "dateDiff",
        "$dateDiff",
        Shape::Named(&[
            required("startDate", 0),
            required("endDate", 1),
            required("unit", 2),
            optional("timezone", 3),
            optional("startOfWeek", 4),
        ]),
    ),
    (
        "dateFromParts",
        "$dateFromParts",
        Shape::Named(&[
            optional("year", 0),
            optional("isoWeekYear", 1),
            optional("month", 2),
            optional("isoWeek", 3),
            optional("day", 4),
            optional("isoDayOfWeek", 5),
            optional("hour", 6),
            optional("minute", 7),
            optional("second", 8),
            optional("millisecond", 9),
            optional("timezone", 10),
        ]),
    ),
    (
        "dateFromString",
        "$dateFromString",
        Shape::Named(&[
            required("dateString", 0),
            optional("format", 1),
            optional("timezone", 2),
            optional("onError", 3),
            optional("onNull", 4),
        ]),
    ),
    (
        "dateSubtract",
        "$dateSubtract",
        Shape::Named(&[
            required("startDate", 0),
            required("unit", 1),
            required("amount", 2),
            optional("timezone", 3),
        ]),
    ),
    (
        "dateToParts",
        "$dateToParts",
        Shape::Named(&[
            required("date", 0),
            optional("timezone", 1),
            optional("iso8601", 2),
        ]),
    ),
    (
        "dateToString",
        "$dateToString",
        Shape::Named(&[
            required("date", 1),
            required("format", 0),
            optional("timezone", 2),
            optional("onNull", 3),
        ]),
    ),
    (
        "dateTrunc",
        "$dateTrunc",
        Shape::Named(&[
            required("date", 0),
            required("unit", 1),
            optional("binSize", 2),
            optional("timezone", 3),
            optional("startOfWeek", 4),
        ]),
    ),
    ("dayOfMonth", "$dayOfMonth", Shape::One),
    ("dayOfWeek", "$dayOfWeek", Shape::One),
    ("dayOfYear", "$dayOfYear", Shape::One),
    ("denseRank", "$denseRank", Shape::Empty),
    (
        "derivative",
        "$derivative",
        Shape::Named(&[required("input", 0), required("unit", 1)]),
    ),
    ("divide", "$divide", Shape::All),
    ("documentNumber", "$documentNumber", Shape::Empty),
    ("eq", "$eq", Shape::All),
    ("exp", "$exp", Shape::One),
    (
        "expMovingAvg",
        "$expMovingAvg",
        Shape::Named(&[required("input", 0), optional("N", 1), optional("alpha", 2)]),
    ),
    (
        "filter",
        "$filter",
        Shape::Named(&[required("input", 0), required("as", 1), required("cond", 2)]),
    ),
    ("first", "$first", Shape::One),
    (
        "firstN",
        "$firstN",
        Shape::Named(&[required("input", 0), required("n", 1)]),
    ),
    (
        "function",
        "$function",
        Shape::Named(&[required("body", 0), required("args", 1), language(2)]),
    ),
    ("floor", "$floor", Shape::One),
    (
        "getField",
        "$getField",
        Shape::Named(&[required("field", 0), optional("input", 1)]),
    ),
    ("gt", "$gt", Shape::All),
    ("gte", "$gte", Shape::All),
    ("hour", "$hour", Shape::One),
    ("ifNull", "$ifNull", Shape::All),
    ("in", "$in", Shape::All),
    ("indexOfArray", "$indexOfArray", Shape::Positions),
    ("indexOfBytes", "$indexOfBytes", Shape::Positions),
    ("indexOfCP", "$indexOfCP", Shape::Positions),
    (
        "integral",
        "$integral",
        Shape::Named(&[required("input", 0), required("unit", 1)]),
    ),
    ("isArray", "$isArray", Shape::One),
    ("isoDayOfWeek", "$isoDayOfWeek", Shape::One),
    ("isoWeek", "$isoWeek", Shape::One),
    ("isoWeekYear", "$isoWeekYear", Shape::One),
    ("last", "$last", Shape::One),
    (
        "lastN",
        "$lastN",
        Shape::Named(&[required("input", 0), required("n", 1)]),
    ),
    (
        "let",
        "$let",
        Shape::Named(&[required("vars", 0), required("in", 1)]),
    ),
    ("linearFill", "$linearFill", Shape::One),
    ("literal", "$literal", Shape::One),
    ("ln", "$ln", Shape::One),
    ("locf", "$locf", Shape::One),
    ("log", "$log", Shape::All),
    ("log10", "$log10", Shape::One),
    ("lt", "$lt", Shape::All),
    ("lte", "$lte", Shape::All),
    (
        "map",
        "$map",
        Shape::Named(&[required("input", 0), required("as", 1), required("in", 2)]),
    ),
    ("max", "$max", Shape::OneOrAll),
    (
        "maxN",
        "$maxN",
        Shape::Named(&[required("input", 0), required("n", 1)]),
    ),
    ("mergeObjects", "$mergeObjects", Shape::OneOrAll),
    ("meta", "$meta", Shape::One),
    ("millisecond", "$millisecond", Shape::One),
    ("min", "$min", Shape::OneOrAll),
    (
        "minN",
        "$minN",
        Shape::Named(&[required("input", 0), required("n", 1)]),
    ),
    ("minute", "$minute", Shape::One),
    ("mod", "$mod", Shape::All),
    ("month", "$month", Shape::One),
    ("multiply", "$multiply", Shape::All),
    ("ne", "$ne", Shape::All),
    ("not", "$not", Shape::One),
    ("pow", "$pow", Shape::All),
    ("push", "$push", Shape::One),
    ("rand", "$rand", Shape::Empty),
    ("range", "$range", Shape::All),
    ("rank", "$rank", Shape::Empty),
    (
        "reduce",
        "$reduce",
        Shape::Named(&[
            required("input", 0),
            required("initialValue", 1),
            required("in", 2),
        ]),
    ),
    ("reverseArray", "$reverseArray", Shape::One),
    ("sampleRate", "$sampleRate", Shape::One),
    ("second", "$second", Shape::One),
    ("setDifference", "$setDifference", Shape::All),
    ("setEquals", "$setEquals", Shape::All),
    (
        "setField",
        "$setField",
        Shape::Named(&[
            required("field", 0),
            required("input", 1),
            required("value", 2),
        ]),
    ),
    ("setIntersection", "$setIntersection", Shape::All),
    ("setIsSubset", "$setIsSubset", Shape::All),
    ("setUnion", "$setUnion", Shape::All),
    (
        "shift",
        "$shift",
        Shape::Named(&[
            required("output", 0),
            required("by", 1),
            optional("default", 2),
        ]),
    ),
    ("size", "$size", Shape::One),
    ("slice", "$slice", Shape::Slice),
    (
        "sortArray",
        "$sortArray",
        Shape::Named(&[required("input", 0), required("sortBy", 1)]),
    ),
    ("split", "$split", Shape::All),
    ("sqrt", "$sqrt", Shape::One),
    ("stdDevPop", "$stdDevPop", Shape::OneOrAll),
    ("stdDevSamp", "$stdDevSamp", Shape::OneOrAll),
    ("strcasecmp", "$strcasecmp", Shape::All),
    ("strLenBytes", "$strLenBytes", Shape::One),
    ("strLenCP", "$strLenCP", Shape::One),
    ("substr", "$substr", Shape::All),
    ("substrBytes", "$substrBytes", Shape::All),
    ("substrCP", "$substrCP", Shape::All),
    ("subtract", "$subtract", Shape::All),
    ("sum", "$sum", Shape::OneOrAll),
    ("toBool", "$toBool", Shape::One),
    ("toDate", "$toDate", Shape::One),
    ("toDecimal", "$toDecimal", Shape::One),
    ("toDouble", "$toDouble", Shape::One),
    ("toInt", "$toInt", Shape::One),
    ("toLong", "$toLong", Shape::One),
    ("toLower", "$toLower", Shape::One),
    ("toObjectId", "$toObjectId", Shape::One),
    (
        "top",
        "$top",
        Shape::Named(&[required("output", 0), required("sortBy", 1)]),
    ),
    (
        "topN",
        "$topN",
        Shape::Named(&[
            required("output", 0),
            required("sortBy", 1),
            required("n", 2),
        ]),
    ),
    ("toString", "$toString", Shape::One),
    ("toUpper", "$toUpper", Shape::One),
    ("trunc", "$trunc", Shape::One),
    ("tsIncrement", "$tsIncrement", Shape::One),
    ("tsSecond", "$tsSecond", Shape::One),
    ("type", "$type", Shape::One),
    ("week", "$week", Shape::One),
    ("year", "$year", Shape::One),
    (
        "zip",
        "$zip",
        Shape::Named(&[
            required("inputs", 0),
            optional("useLongestLength", 1),
            optional("defaults", 2),
        ]),
    ),
    ("or", "$or", Shape::All),
    ("arrayToObject", "$arrayToObject", Shape::One),
    ("objectToArray", "$objectToArray", Shape::One),
    (
        "regexFind",
        "$regexFind",
        Shape::Named(&[
            required("input", 0),
            required("regex", 1),
            optional("options", 2),
        ]),
    ),
    (
        "regexFindAll",
        "$regexFindAll",
        Shape::Named(&[
            required("input", 0),
            required("regex", 1),
            optional("options", 2),
        ]),
    ),
    (
        "regexMatch",
        "$regexMatch",
        Shape::Named(&[
            required("input", 0),
            required("regex", 1),
            optional("options", 2),
        ]),
    ),
    (
        "replaceAll",
        "$replaceAll",
        Shape::Named(&[
            required("input", 0),
            required("find", 1),
            required("replacement", 2),
        ]),
    ),
    (
        "replaceOne",
        "$replaceOne",
        Shape::Named(&[
            required("input", 0),
            required("find", 1),
            required("replacement", 2),
        ]),
    ),
    ("round", "$round", Shape::All),
    ("trim", "$trim", Shape::All),
    ("ltrim", "$ltrim", Shape::All),
    ("rtrim", "$rtrim", Shape::All),
    ("sin", "$sin", Shape::One),
    ("cos", "$cos", Shape::One),
    ("tan", "$tan", Shape::One),
    ("asin", "$asin", Shape::One),
    ("acos", "$acos", Shape::One),
    ("atan", "$atan", Shape::One),
    ("atan2", "$atan2", Shape::All),
    ("asinh", "$asinh", Shape::One),
    ("acosh", "$acosh", Shape::One),
    ("atanh", "$atanh", Shape::One),
    ("sinh", "$sinh", Shape::One),
    ("cosh", "$cosh", Shape::One),
    ("tanh", "$tanh", Shape::One),
    ("degreesToRadians", "$degreesToRadians", Shape::One),
    ("radiansToDegrees", "$radiansToDegrees", Shape::One),
    (
        "convert",
        "$convert",
        Shape::Named(&[
            required("input", 0),
            required("to", 1),
            optional("onError", 2),
            optional("onNull", 3),
        ]),
    ),
    ("isNumber", "$isNumber", Shape::One),
];

/// The operator that a method adds and the argument of the operator;
/// `None` for the name of another method.
pub(super) fn operator(method: &str, arguments: &[Value]) -> Option<(&'static str, Value)> {
    OPERATORS
        .iter()
        .find(|(name, ..)| name.eq_ignore_ascii_case(method))
        .map(|(_, operator, shape)| (*operator, shape.argument(arguments)))
}

/// Named arguments in the order of the parameters of a method.
fn named(method: &str, arguments: &PhpArray) -> Vec<Value> {
    let Some((_, _, Shape::Named(names))) = OPERATORS.iter().find(|(name, ..)| *name == method)
    else {
        return Vec::new();
    };
    let mut values = vec![Value::Null; names.len()];
    for name in *names {
        if let Some(value) = arguments.get(&Key::from(name.name))
            && let Some(slot) = values.get_mut(name.index)
        {
            *slot = value.clone();
        }
    }
    values
}

/// Something that builds an aggregation expression: [`Expr`] itself, or a
/// stage with an expression.
///
/// [`Expr`]: super::Expr
pub trait Operate: Sized {
    /// Calls the method of the expression with this PHP name. An error stays
    /// in the expression until it is read.
    #[must_use]
    fn operate(&self, method: &str, arguments: Vec<Value>) -> Self;
}

/// The accumulator operators (`GroupAccumulatorOperators` and the part of
/// `WindowOperators` that is the same).
pub trait AccumulatorOperators: Operate {
    /// `accumulator($init, $accumulate, $accumulateArgs, $merge, $initArgs, $finalize, $lang)`: `$accumulator`.
    /// The arguments are named, as in PHP 8: `php_array! { "init" => ... }`.
    #[must_use]
    fn accumulator(&self, arguments: &PhpArray) -> Self {
        self.operate("accumulator", named("accumulator", arguments))
    }

    /// `addToSet($expression)`: `$addToSet`.
    #[must_use]
    fn add_to_set(&self, expression: impl Into<Value>) -> Self {
        self.operate("addToSet", vec![expression.into()])
    }

    /// `avg($expression, ...$expressions)`: `$avg`.
    #[must_use]
    fn avg(&self, arguments: impl IntoArguments) -> Self {
        self.operate("avg", arguments.into_arguments())
    }

    /// `bottom($output, $sortBy)`: `$bottom`.
    #[must_use]
    fn bottom(&self, output: impl Into<Value>, sort_by: impl Into<Value>) -> Self {
        self.operate("bottom", vec![output.into(), sort_by.into()])
    }

    /// `bottomN($output, $sortBy, $n)`: `$bottomN`.
    #[must_use]
    fn bottom_n(
        &self,
        output: impl Into<Value>,
        sort_by: impl Into<Value>,
        n: impl Into<Value>,
    ) -> Self {
        self.operate("bottomN", vec![output.into(), sort_by.into(), n.into()])
    }

    /// `countDocuments()`: `$count`.
    #[must_use]
    fn count_documents(&self) -> Self {
        self.operate("countDocuments", vec![])
    }

    /// `first($expression)`: `$first`.
    #[must_use]
    fn first(&self, expression: impl Into<Value>) -> Self {
        self.operate("first", vec![expression.into()])
    }

    /// `firstN($expression, $n)`: `$firstN`.
    #[must_use]
    fn first_n(&self, expression: impl Into<Value>, n: impl Into<Value>) -> Self {
        self.operate("firstN", vec![expression.into(), n.into()])
    }

    /// `function($body, $args, $lang)`: `$function`.
    /// `Value::Null` leaves out `lang`.
    #[must_use]
    fn function(
        &self,
        body: impl Into<Value>,
        args: impl Into<Value>,
        lang: impl Into<Value>,
    ) -> Self {
        self.operate("function", vec![body.into(), args.into(), lang.into()])
    }

    /// `last($expression)`: `$last`.
    #[must_use]
    fn last(&self, expression: impl Into<Value>) -> Self {
        self.operate("last", vec![expression.into()])
    }

    /// `lastN($expression, $n)`: `$lastN`.
    #[must_use]
    fn last_n(&self, expression: impl Into<Value>, n: impl Into<Value>) -> Self {
        self.operate("lastN", vec![expression.into(), n.into()])
    }

    /// `max($expression, ...$expressions)`: `$max`.
    #[must_use]
    fn max(&self, arguments: impl IntoArguments) -> Self {
        self.operate("max", arguments.into_arguments())
    }

    /// `maxN($expression, $n)`: `$maxN`.
    #[must_use]
    fn max_n(&self, expression: impl Into<Value>, n: impl Into<Value>) -> Self {
        self.operate("maxN", vec![expression.into(), n.into()])
    }

    /// `mergeObjects($expression, ...$expressions)`: `$mergeObjects`.
    #[must_use]
    fn merge_objects(&self, arguments: impl IntoArguments) -> Self {
        self.operate("mergeObjects", arguments.into_arguments())
    }

    /// `min($expression, ...$expressions)`: `$min`.
    #[must_use]
    fn min(&self, arguments: impl IntoArguments) -> Self {
        self.operate("min", arguments.into_arguments())
    }

    /// `minN($expression, $n)`: `$minN`.
    #[must_use]
    fn min_n(&self, expression: impl Into<Value>, n: impl Into<Value>) -> Self {
        self.operate("minN", vec![expression.into(), n.into()])
    }

    /// `push($expression)`: `$push`.
    #[must_use]
    fn push(&self, expression: impl Into<Value>) -> Self {
        self.operate("push", vec![expression.into()])
    }

    /// `stdDevPop($expression, ...$expressions)`: `$stdDevPop`.
    #[must_use]
    fn std_dev_pop(&self, arguments: impl IntoArguments) -> Self {
        self.operate("stdDevPop", arguments.into_arguments())
    }

    /// `stdDevSamp($expression, ...$expressions)`: `$stdDevSamp`.
    #[must_use]
    fn std_dev_samp(&self, arguments: impl IntoArguments) -> Self {
        self.operate("stdDevSamp", arguments.into_arguments())
    }

    /// `sum($expression, ...$expressions)`: `$sum`.
    #[must_use]
    fn sum(&self, arguments: impl IntoArguments) -> Self {
        self.operate("sum", arguments.into_arguments())
    }

    /// `top($output, $sortBy)`: `$top`.
    #[must_use]
    fn top(&self, output: impl Into<Value>, sort_by: impl Into<Value>) -> Self {
        self.operate("top", vec![output.into(), sort_by.into()])
    }

    /// `topN($output, $sortBy, $n)`: `$topN`.
    #[must_use]
    fn top_n(
        &self,
        output: impl Into<Value>,
        sort_by: impl Into<Value>,
        n: impl Into<Value>,
    ) -> Self {
        self.operate("topN", vec![output.into(), sort_by.into(), n.into()])
    }
}

/// The operators that only `$setWindowFields` has (`WindowOperators`).
pub trait WindowOperators: Operate {
    /// `covariancePop($expression1, $expression2)`: `$covariancePop`.
    #[must_use]
    fn covariance_pop(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate(
            "covariancePop",
            vec![expression1.into(), expression2.into()],
        )
    }

    /// `covarianceSamp($expression1, $expression2)`: `$covarianceSamp`.
    #[must_use]
    fn covariance_samp(
        &self,
        expression1: impl Into<Value>,
        expression2: impl Into<Value>,
    ) -> Self {
        self.operate(
            "covarianceSamp",
            vec![expression1.into(), expression2.into()],
        )
    }

    /// `denseRank()`: `$denseRank`.
    #[must_use]
    fn dense_rank(&self) -> Self {
        self.operate("denseRank", vec![])
    }

    /// `derivative($input, $unit)`: `$derivative`.
    #[must_use]
    fn derivative(&self, input: impl Into<Value>, unit: impl Into<Value>) -> Self {
        self.operate("derivative", vec![input.into(), unit.into()])
    }

    /// `documentNumber()`: `$documentNumber`.
    #[must_use]
    fn document_number(&self) -> Self {
        self.operate("documentNumber", vec![])
    }

    /// `expMovingAvg($input, $n, $alpha)`: `$expMovingAvg`.
    /// `Value::Null` leaves out `n` or `alpha`.
    #[must_use]
    fn exp_moving_avg(
        &self,
        input: impl Into<Value>,
        n: impl Into<Value>,
        alpha: impl Into<Value>,
    ) -> Self {
        self.operate("expMovingAvg", vec![input.into(), n.into(), alpha.into()])
    }

    /// `integral($input, $unit)`: `$integral`.
    #[must_use]
    fn integral(&self, input: impl Into<Value>, unit: impl Into<Value>) -> Self {
        self.operate("integral", vec![input.into(), unit.into()])
    }

    /// `linearFill($expression)`: `$linearFill`.
    #[must_use]
    fn linear_fill(&self, expression: impl Into<Value>) -> Self {
        self.operate("linearFill", vec![expression.into()])
    }

    /// `locf($expression)`: `$locf`.
    #[must_use]
    fn locf(&self, expression: impl Into<Value>) -> Self {
        self.operate("locf", vec![expression.into()])
    }

    /// `rank()`: `$rank`.
    #[must_use]
    fn rank(&self) -> Self {
        self.operate("rank", vec![])
    }

    /// `shift($output, $by, $default)`: `$shift`.
    /// `Value::Null` leaves out `default`.
    #[must_use]
    fn shift(
        &self,
        output: impl Into<Value>,
        by: impl Into<Value>,
        default: impl Into<Value>,
    ) -> Self {
        self.operate("shift", vec![output.into(), by.into(), default.into()])
    }
}

/// The operators of an expression: all the other operator interfaces.
pub trait ExpressionOperators: Operate {
    /// `field($fieldName)`: sets the current field.
    #[must_use]
    fn field(&self, field_name: &str) -> Self {
        self.operate("field", vec![field_name.into()])
    }

    /// `expression($value)`: the value of the current field.
    #[must_use]
    fn expression(&self, value: impl Into<Value>) -> Self {
        self.operate("expression", vec![value.into()])
    }

    /// `addAnd($expression, ...$expressions)`: adds expressions to `$and`.
    #[must_use]
    fn add_and(&self, arguments: impl IntoArguments) -> Self {
        self.operate("addAnd", arguments.into_arguments())
    }

    /// `addOr($expression, ...$expressions)`: adds expressions to `$or`.
    #[must_use]
    fn add_or(&self, arguments: impl IntoArguments) -> Self {
        self.operate("addOr", arguments.into_arguments())
    }

    /// `switch()`: starts a `$switch`.
    #[must_use]
    fn switch(&self) -> Self {
        self.operate("switch", Vec::new())
    }

    /// `case($expression)`: starts a branch of the `$switch`.
    #[must_use]
    fn case(&self, expression: impl Into<Value>) -> Self {
        self.operate("case", vec![expression.into()])
    }

    /// `then($expression)`: ends the branch.
    #[must_use]
    fn then(&self, expression: impl Into<Value>) -> Self {
        self.operate("then", vec![expression.into()])
    }

    /// `default($expression)`: the value without a matching branch.
    #[must_use]
    fn default(&self, expression: impl Into<Value>) -> Self {
        self.operate("default", vec![expression.into()])
    }

    /// `abs($number)`: `$abs`.
    #[must_use]
    fn abs(&self, number: impl Into<Value>) -> Self {
        self.operate("abs", vec![number.into()])
    }

    /// `add($expression1, $expression2, ...$expressions)`: `$add`.
    #[must_use]
    fn add(&self, arguments: impl IntoArguments) -> Self {
        self.operate("add", arguments.into_arguments())
    }

    /// `allElementsTrue($expression)`: `$allElementsTrue`.
    #[must_use]
    fn all_elements_true(&self, expression: impl Into<Value>) -> Self {
        self.operate("allElementsTrue", vec![expression.into()])
    }

    /// `and($expression, ...$expressions)`: `$and`.
    #[must_use]
    fn and(&self, arguments: impl IntoArguments) -> Self {
        self.operate("and", arguments.into_arguments())
    }

    /// `anyElementTrue($expression)`: `$anyElementTrue`.
    #[must_use]
    fn any_element_true(&self, expression: impl Into<Value>) -> Self {
        self.operate("anyElementTrue", vec![expression.into()])
    }

    /// `arrayElemAt($array, $index)`: `$arrayElemAt`.
    #[must_use]
    fn array_elem_at(&self, array: impl Into<Value>, index: impl Into<Value>) -> Self {
        self.operate("arrayElemAt", vec![array.into(), index.into()])
    }

    /// `binarySize($expression)`: `$binarySize`.
    #[must_use]
    fn binary_size(&self, expression: impl Into<Value>) -> Self {
        self.operate("binarySize", vec![expression.into()])
    }

    /// `bsonSize($expression)`: `$bsonSize`.
    #[must_use]
    fn bson_size(&self, expression: impl Into<Value>) -> Self {
        self.operate("bsonSize", vec![expression.into()])
    }

    /// `ceil($number)`: `$ceil`.
    #[must_use]
    fn ceil(&self, number: impl Into<Value>) -> Self {
        self.operate("ceil", vec![number.into()])
    }

    /// `cmp($expression1, $expression2)`: `$cmp`.
    #[must_use]
    fn cmp(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("cmp", vec![expression1.into(), expression2.into()])
    }

    /// `concat($expression1, $expression2, ...$expressions)`: `$concat`.
    #[must_use]
    fn concat(&self, arguments: impl IntoArguments) -> Self {
        self.operate("concat", arguments.into_arguments())
    }

    /// `concatArrays($array1, $array2, ...$arrays)`: `$concatArrays`.
    #[must_use]
    fn concat_arrays(&self, arguments: impl IntoArguments) -> Self {
        self.operate("concatArrays", arguments.into_arguments())
    }

    /// `cond($if, $then, $else)`: `$cond`.
    #[must_use]
    fn cond(
        &self,
        condition: impl Into<Value>,
        then: impl Into<Value>,
        otherwise: impl Into<Value>,
    ) -> Self {
        self.operate(
            "cond",
            vec![condition.into(), then.into(), otherwise.into()],
        )
    }

    /// `dateAdd($startDate, $unit, $amount, $timezone)`: `$dateAdd`.
    /// `Value::Null` leaves out `timezone`.
    #[must_use]
    fn date_add(
        &self,
        start_date: impl Into<Value>,
        unit: impl Into<Value>,
        amount: impl Into<Value>,
        timezone: impl Into<Value>,
    ) -> Self {
        self.operate(
            "dateAdd",
            vec![
                start_date.into(),
                unit.into(),
                amount.into(),
                timezone.into(),
            ],
        )
    }

    /// `dateDiff($startDate, $endDate, $unit, $timezone, $startOfWeek)`: `$dateDiff`.
    /// `Value::Null` leaves out `timezone` or `start_of_week`.
    #[must_use]
    fn date_diff(
        &self,
        start_date: impl Into<Value>,
        end_date: impl Into<Value>,
        unit: impl Into<Value>,
        timezone: impl Into<Value>,
        start_of_week: impl Into<Value>,
    ) -> Self {
        self.operate(
            "dateDiff",
            vec![
                start_date.into(),
                end_date.into(),
                unit.into(),
                timezone.into(),
                start_of_week.into(),
            ],
        )
    }

    /// `dateFromParts($year, $isoWeekYear, $month, $isoWeek, $day, $isoDayOfWeek, $hour, $minute, $second, $millisecond, $timezone)`: `$dateFromParts`.
    /// The arguments are named, as in PHP 8: `php_array! { "year" => ... }`.
    #[must_use]
    fn date_from_parts(&self, arguments: &PhpArray) -> Self {
        self.operate("dateFromParts", named("dateFromParts", arguments))
    }

    /// `dateFromString($dateString, $format, $timezone, $onError, $onNull)`: `$dateFromString`.
    /// `Value::Null` leaves out `format`, `timezone`, `on_error` or `on_null`.
    #[must_use]
    fn date_from_string(
        &self,
        date_string: impl Into<Value>,
        format: impl Into<Value>,
        timezone: impl Into<Value>,
        on_error: impl Into<Value>,
        on_null: impl Into<Value>,
    ) -> Self {
        self.operate(
            "dateFromString",
            vec![
                date_string.into(),
                format.into(),
                timezone.into(),
                on_error.into(),
                on_null.into(),
            ],
        )
    }

    /// `dateSubtract($startDate, $unit, $amount, $timezone)`: `$dateSubtract`.
    /// `Value::Null` leaves out `timezone`.
    #[must_use]
    fn date_subtract(
        &self,
        start_date: impl Into<Value>,
        unit: impl Into<Value>,
        amount: impl Into<Value>,
        timezone: impl Into<Value>,
    ) -> Self {
        self.operate(
            "dateSubtract",
            vec![
                start_date.into(),
                unit.into(),
                amount.into(),
                timezone.into(),
            ],
        )
    }

    /// `dateToParts($date, $timezone, $iso8601)`: `$dateToParts`.
    /// `Value::Null` leaves out `timezone` or `iso8601`.
    #[must_use]
    fn date_to_parts(
        &self,
        date: impl Into<Value>,
        timezone: impl Into<Value>,
        iso8601: impl Into<Value>,
    ) -> Self {
        self.operate(
            "dateToParts",
            vec![date.into(), timezone.into(), iso8601.into()],
        )
    }

    /// `dateToString($format, $expression, $timezone, $onNull)`: `$dateToString`.
    /// `Value::Null` leaves out `timezone` or `on_null`.
    #[must_use]
    fn date_to_string(
        &self,
        format: impl Into<Value>,
        expression: impl Into<Value>,
        timezone: impl Into<Value>,
        on_null: impl Into<Value>,
    ) -> Self {
        self.operate(
            "dateToString",
            vec![
                format.into(),
                expression.into(),
                timezone.into(),
                on_null.into(),
            ],
        )
    }

    /// `dateTrunc($date, $unit, $binSize, $timezone, $startOfWeek)`: `$dateTrunc`.
    /// `Value::Null` leaves out `bin_size`, `timezone` or `start_of_week`.
    #[must_use]
    fn date_trunc(
        &self,
        date: impl Into<Value>,
        unit: impl Into<Value>,
        bin_size: impl Into<Value>,
        timezone: impl Into<Value>,
        start_of_week: impl Into<Value>,
    ) -> Self {
        self.operate(
            "dateTrunc",
            vec![
                date.into(),
                unit.into(),
                bin_size.into(),
                timezone.into(),
                start_of_week.into(),
            ],
        )
    }

    /// `dayOfMonth($expression)`: `$dayOfMonth`.
    #[must_use]
    fn day_of_month(&self, expression: impl Into<Value>) -> Self {
        self.operate("dayOfMonth", vec![expression.into()])
    }

    /// `dayOfWeek($expression)`: `$dayOfWeek`.
    #[must_use]
    fn day_of_week(&self, expression: impl Into<Value>) -> Self {
        self.operate("dayOfWeek", vec![expression.into()])
    }

    /// `dayOfYear($expression)`: `$dayOfYear`.
    #[must_use]
    fn day_of_year(&self, expression: impl Into<Value>) -> Self {
        self.operate("dayOfYear", vec![expression.into()])
    }

    /// `divide($expression1, $expression2)`: `$divide`.
    #[must_use]
    fn divide(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("divide", vec![expression1.into(), expression2.into()])
    }

    /// `eq($expression1, $expression2)`: `$eq`.
    #[must_use]
    fn eq(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("eq", vec![expression1.into(), expression2.into()])
    }

    /// `exp($exponent)`: `$exp`.
    #[must_use]
    fn exp(&self, exponent: impl Into<Value>) -> Self {
        self.operate("exp", vec![exponent.into()])
    }

    /// `filter($input, $as, $cond)`: `$filter`.
    #[must_use]
    fn filter(
        &self,
        input: impl Into<Value>,
        r#as: impl Into<Value>,
        cond: impl Into<Value>,
    ) -> Self {
        self.operate("filter", vec![input.into(), r#as.into(), cond.into()])
    }

    /// `floor($number)`: `$floor`.
    #[must_use]
    fn floor(&self, number: impl Into<Value>) -> Self {
        self.operate("floor", vec![number.into()])
    }

    /// `getField($field, $input)`: `$getField`.
    /// `Value::Null` leaves out `input`.
    #[must_use]
    fn get_field(&self, field: impl Into<Value>, input: impl Into<Value>) -> Self {
        self.operate("getField", vec![field.into(), input.into()])
    }

    /// `gt($expression1, $expression2)`: `$gt`.
    #[must_use]
    fn gt(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("gt", vec![expression1.into(), expression2.into()])
    }

    /// `gte($expression1, $expression2)`: `$gte`.
    #[must_use]
    fn gte(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("gte", vec![expression1.into(), expression2.into()])
    }

    /// `hour($expression)`: `$hour`.
    #[must_use]
    fn hour(&self, expression: impl Into<Value>) -> Self {
        self.operate("hour", vec![expression.into()])
    }

    /// `ifNull($expression, $replacementExpression)`: `$ifNull`.
    #[must_use]
    fn if_null(
        &self,
        expression: impl Into<Value>,
        replacement_expression: impl Into<Value>,
    ) -> Self {
        self.operate(
            "ifNull",
            vec![expression.into(), replacement_expression.into()],
        )
    }

    /// `in($expression, $arrayExpression)`: `$in`.
    #[must_use]
    fn r#in(&self, expression: impl Into<Value>, array_expression: impl Into<Value>) -> Self {
        self.operate("in", vec![expression.into(), array_expression.into()])
    }

    /// `indexOfArray($arrayExpression, $searchExpression, $start, $end)`: `$indexOfArray`.
    #[must_use]
    fn index_of_array(&self, arguments: impl IntoArguments) -> Self {
        self.operate("indexOfArray", arguments.into_arguments())
    }

    /// `indexOfBytes($stringExpression, $substringExpression, $start, $end)`: `$indexOfBytes`.
    #[must_use]
    fn index_of_bytes(&self, arguments: impl IntoArguments) -> Self {
        self.operate("indexOfBytes", arguments.into_arguments())
    }

    /// `indexOfCP($stringExpression, $substringExpression, $start, $end)`: `$indexOfCP`.
    #[must_use]
    fn index_of_cp(&self, arguments: impl IntoArguments) -> Self {
        self.operate("indexOfCP", arguments.into_arguments())
    }

    /// `isArray($expression)`: `$isArray`.
    #[must_use]
    fn is_array(&self, expression: impl Into<Value>) -> Self {
        self.operate("isArray", vec![expression.into()])
    }

    /// `isoDayOfWeek($expression)`: `$isoDayOfWeek`.
    #[must_use]
    fn iso_day_of_week(&self, expression: impl Into<Value>) -> Self {
        self.operate("isoDayOfWeek", vec![expression.into()])
    }

    /// `isoWeek($expression)`: `$isoWeek`.
    #[must_use]
    fn iso_week(&self, expression: impl Into<Value>) -> Self {
        self.operate("isoWeek", vec![expression.into()])
    }

    /// `isoWeekYear($expression)`: `$isoWeekYear`.
    #[must_use]
    fn iso_week_year(&self, expression: impl Into<Value>) -> Self {
        self.operate("isoWeekYear", vec![expression.into()])
    }

    /// `let($vars, $in)`: `$let`.
    #[must_use]
    fn r#let(&self, vars: impl Into<Value>, r#in: impl Into<Value>) -> Self {
        self.operate("let", vec![vars.into(), r#in.into()])
    }

    /// `literal($value)`: `$literal`.
    #[must_use]
    fn literal(&self, value: impl Into<Value>) -> Self {
        self.operate("literal", vec![value.into()])
    }

    /// `ln($number)`: `$ln`.
    #[must_use]
    fn ln(&self, number: impl Into<Value>) -> Self {
        self.operate("ln", vec![number.into()])
    }

    /// `log($number, $base)`: `$log`.
    #[must_use]
    fn log(&self, number: impl Into<Value>, base: impl Into<Value>) -> Self {
        self.operate("log", vec![number.into(), base.into()])
    }

    /// `log10($number)`: `$log10`.
    #[must_use]
    fn log10(&self, number: impl Into<Value>) -> Self {
        self.operate("log10", vec![number.into()])
    }

    /// `lt($expression1, $expression2)`: `$lt`.
    #[must_use]
    fn lt(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("lt", vec![expression1.into(), expression2.into()])
    }

    /// `lte($expression1, $expression2)`: `$lte`.
    #[must_use]
    fn lte(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("lte", vec![expression1.into(), expression2.into()])
    }

    /// `map($input, $as, $in)`: `$map`.
    #[must_use]
    fn map(&self, input: impl Into<Value>, r#as: impl Into<Value>, r#in: impl Into<Value>) -> Self {
        self.operate("map", vec![input.into(), r#as.into(), r#in.into()])
    }

    /// `meta($metaDataKeyword)`: `$meta`.
    #[must_use]
    fn meta(&self, meta_data_keyword: impl Into<Value>) -> Self {
        self.operate("meta", vec![meta_data_keyword.into()])
    }

    /// `millisecond($expression)`: `$millisecond`.
    #[must_use]
    fn millisecond(&self, expression: impl Into<Value>) -> Self {
        self.operate("millisecond", vec![expression.into()])
    }

    /// `minute($expression)`: `$minute`.
    #[must_use]
    fn minute(&self, expression: impl Into<Value>) -> Self {
        self.operate("minute", vec![expression.into()])
    }

    /// `mod($expression1, $expression2)`: `$mod`.
    #[must_use]
    fn r#mod(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("mod", vec![expression1.into(), expression2.into()])
    }

    /// `month($expression)`: `$month`.
    #[must_use]
    fn month(&self, expression: impl Into<Value>) -> Self {
        self.operate("month", vec![expression.into()])
    }

    /// `multiply($expression1, $expression2, ...$expressions)`: `$multiply`.
    #[must_use]
    fn multiply(&self, arguments: impl IntoArguments) -> Self {
        self.operate("multiply", arguments.into_arguments())
    }

    /// `ne($expression1, $expression2)`: `$ne`.
    #[must_use]
    fn ne(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("ne", vec![expression1.into(), expression2.into()])
    }

    /// `not($expression)`: `$not`.
    #[must_use]
    fn not(&self, expression: impl Into<Value>) -> Self {
        self.operate("not", vec![expression.into()])
    }

    /// `pow($number, $exponent)`: `$pow`.
    #[must_use]
    fn pow(&self, number: impl Into<Value>, exponent: impl Into<Value>) -> Self {
        self.operate("pow", vec![number.into(), exponent.into()])
    }

    /// `rand()`: `$rand`.
    #[must_use]
    fn rand(&self) -> Self {
        self.operate("rand", vec![])
    }

    /// `range($start, $end, $step)`: `$range`.
    #[must_use]
    fn range(&self, arguments: impl IntoArguments) -> Self {
        self.operate("range", arguments.into_arguments())
    }

    /// `reduce($input, $initialValue, $in)`: `$reduce`.
    #[must_use]
    fn reduce(
        &self,
        input: impl Into<Value>,
        initial_value: impl Into<Value>,
        r#in: impl Into<Value>,
    ) -> Self {
        self.operate(
            "reduce",
            vec![input.into(), initial_value.into(), r#in.into()],
        )
    }

    /// `reverseArray($expression)`: `$reverseArray`.
    #[must_use]
    fn reverse_array(&self, expression: impl Into<Value>) -> Self {
        self.operate("reverseArray", vec![expression.into()])
    }

    /// `sampleRate($rate)`: `$sampleRate`.
    #[must_use]
    fn sample_rate(&self, rate: impl Into<Value>) -> Self {
        self.operate("sampleRate", vec![rate.into()])
    }

    /// `second($expression)`: `$second`.
    #[must_use]
    fn second(&self, expression: impl Into<Value>) -> Self {
        self.operate("second", vec![expression.into()])
    }

    /// `setDifference($expression1, $expression2)`: `$setDifference`.
    #[must_use]
    fn set_difference(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate(
            "setDifference",
            vec![expression1.into(), expression2.into()],
        )
    }

    /// `setEquals($expression1, $expression2, ...$expressions)`: `$setEquals`.
    #[must_use]
    fn set_equals(&self, arguments: impl IntoArguments) -> Self {
        self.operate("setEquals", arguments.into_arguments())
    }

    /// `setField($field, $input, $value)`: `$setField`.
    #[must_use]
    fn set_field(
        &self,
        field: impl Into<Value>,
        input: impl Into<Value>,
        value: impl Into<Value>,
    ) -> Self {
        self.operate("setField", vec![field.into(), input.into(), value.into()])
    }

    /// `setIntersection($expression1, $expression2, ...$expressions)`: `$setIntersection`.
    #[must_use]
    fn set_intersection(&self, arguments: impl IntoArguments) -> Self {
        self.operate("setIntersection", arguments.into_arguments())
    }

    /// `setIsSubset($expression1, $expression2)`: `$setIsSubset`.
    #[must_use]
    fn set_is_subset(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("setIsSubset", vec![expression1.into(), expression2.into()])
    }

    /// `setUnion($expression1, $expression2, ...$expressions)`: `$setUnion`.
    #[must_use]
    fn set_union(&self, arguments: impl IntoArguments) -> Self {
        self.operate("setUnion", arguments.into_arguments())
    }

    /// `size($expression)`: `$size`.
    #[must_use]
    fn size(&self, expression: impl Into<Value>) -> Self {
        self.operate("size", vec![expression.into()])
    }

    /// `slice($array, $n, $position)`: `$slice`.
    /// `Value::Null` leaves out `position`.
    #[must_use]
    fn slice(
        &self,
        array: impl Into<Value>,
        n: impl Into<Value>,
        position: impl Into<Value>,
    ) -> Self {
        self.operate("slice", vec![array.into(), n.into(), position.into()])
    }

    /// `sortArray($input, $sortBy)`: `$sortArray`.
    #[must_use]
    fn sort_array(&self, input: impl Into<Value>, sort_by: impl Into<Value>) -> Self {
        self.operate("sortArray", vec![input.into(), sort_by.into()])
    }

    /// `split($string, $delimiter)`: `$split`.
    #[must_use]
    fn split(&self, string: impl Into<Value>, delimiter: impl Into<Value>) -> Self {
        self.operate("split", vec![string.into(), delimiter.into()])
    }

    /// `sqrt($expression)`: `$sqrt`.
    #[must_use]
    fn sqrt(&self, expression: impl Into<Value>) -> Self {
        self.operate("sqrt", vec![expression.into()])
    }

    /// `strcasecmp($expression1, $expression2)`: `$strcasecmp`.
    #[must_use]
    fn strcasecmp(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("strcasecmp", vec![expression1.into(), expression2.into()])
    }

    /// `strLenBytes($string)`: `$strLenBytes`.
    #[must_use]
    fn str_len_bytes(&self, string: impl Into<Value>) -> Self {
        self.operate("strLenBytes", vec![string.into()])
    }

    /// `strLenCP($string)`: `$strLenCP`.
    #[must_use]
    fn str_len_cp(&self, string: impl Into<Value>) -> Self {
        self.operate("strLenCP", vec![string.into()])
    }

    /// `substr($string, $start, $length)`: `$substr`.
    #[must_use]
    fn substr(
        &self,
        string: impl Into<Value>,
        start: impl Into<Value>,
        length: impl Into<Value>,
    ) -> Self {
        self.operate("substr", vec![string.into(), start.into(), length.into()])
    }

    /// `substrBytes($string, $start, $count)`: `$substrBytes`.
    #[must_use]
    fn substr_bytes(
        &self,
        string: impl Into<Value>,
        start: impl Into<Value>,
        count: impl Into<Value>,
    ) -> Self {
        self.operate(
            "substrBytes",
            vec![string.into(), start.into(), count.into()],
        )
    }

    /// `substrCP($string, $start, $count)`: `$substrCP`.
    #[must_use]
    fn substr_cp(
        &self,
        string: impl Into<Value>,
        start: impl Into<Value>,
        count: impl Into<Value>,
    ) -> Self {
        self.operate("substrCP", vec![string.into(), start.into(), count.into()])
    }

    /// `subtract($expression1, $expression2)`: `$subtract`.
    #[must_use]
    fn subtract(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("subtract", vec![expression1.into(), expression2.into()])
    }

    /// `toBool($expression)`: `$toBool`.
    #[must_use]
    fn to_bool(&self, expression: impl Into<Value>) -> Self {
        self.operate("toBool", vec![expression.into()])
    }

    /// `toDate($expression)`: `$toDate`.
    #[must_use]
    fn to_date(&self, expression: impl Into<Value>) -> Self {
        self.operate("toDate", vec![expression.into()])
    }

    /// `toDecimal($expression)`: `$toDecimal`.
    #[must_use]
    fn to_decimal(&self, expression: impl Into<Value>) -> Self {
        self.operate("toDecimal", vec![expression.into()])
    }

    /// `toDouble($expression)`: `$toDouble`.
    #[must_use]
    fn to_double(&self, expression: impl Into<Value>) -> Self {
        self.operate("toDouble", vec![expression.into()])
    }

    /// `toInt($expression)`: `$toInt`.
    #[must_use]
    fn to_int(&self, expression: impl Into<Value>) -> Self {
        self.operate("toInt", vec![expression.into()])
    }

    /// `toLong($expression)`: `$toLong`.
    #[must_use]
    fn to_long(&self, expression: impl Into<Value>) -> Self {
        self.operate("toLong", vec![expression.into()])
    }

    /// `toLower($expression)`: `$toLower`.
    #[must_use]
    fn to_lower(&self, expression: impl Into<Value>) -> Self {
        self.operate("toLower", vec![expression.into()])
    }

    /// `toObjectId($expression)`: `$toObjectId`.
    #[must_use]
    fn to_object_id(&self, expression: impl Into<Value>) -> Self {
        self.operate("toObjectId", vec![expression.into()])
    }

    /// `toString($expression)`: `$toString`.
    #[must_use]
    fn to_string(&self, expression: impl Into<Value>) -> Self {
        self.operate("toString", vec![expression.into()])
    }

    /// `toUpper($expression)`: `$toUpper`.
    #[must_use]
    fn to_upper(&self, expression: impl Into<Value>) -> Self {
        self.operate("toUpper", vec![expression.into()])
    }

    /// `trunc($number)`: `$trunc`.
    #[must_use]
    fn trunc(&self, number: impl Into<Value>) -> Self {
        self.operate("trunc", vec![number.into()])
    }

    /// `tsIncrement($expression)`: `$tsIncrement`.
    #[must_use]
    fn ts_increment(&self, expression: impl Into<Value>) -> Self {
        self.operate("tsIncrement", vec![expression.into()])
    }

    /// `tsSecond($expression)`: `$tsSecond`.
    #[must_use]
    fn ts_second(&self, expression: impl Into<Value>) -> Self {
        self.operate("tsSecond", vec![expression.into()])
    }

    /// `type($expression)`: `$type`.
    #[must_use]
    fn r#type(&self, expression: impl Into<Value>) -> Self {
        self.operate("type", vec![expression.into()])
    }

    /// `week($expression)`: `$week`.
    #[must_use]
    fn week(&self, expression: impl Into<Value>) -> Self {
        self.operate("week", vec![expression.into()])
    }

    /// `year($expression)`: `$year`.
    #[must_use]
    fn year(&self, expression: impl Into<Value>) -> Self {
        self.operate("year", vec![expression.into()])
    }

    /// `zip($inputs, $useLongestLength, $defaults)`: `$zip`.
    /// `Value::Null` leaves out `use_longest_length` or `defaults`.
    #[must_use]
    fn zip(
        &self,
        inputs: impl Into<Value>,
        use_longest_length: impl Into<Value>,
        defaults: impl Into<Value>,
    ) -> Self {
        self.operate(
            "zip",
            vec![inputs.into(), use_longest_length.into(), defaults.into()],
        )
    }

    /// `or($expression, ...$expressions)`: `$or`.
    #[must_use]
    fn or(&self, arguments: impl IntoArguments) -> Self {
        self.operate("or", arguments.into_arguments())
    }

    /// `arrayToObject($array)`: `$arrayToObject`.
    #[must_use]
    fn array_to_object(&self, array: impl Into<Value>) -> Self {
        self.operate("arrayToObject", vec![array.into()])
    }

    /// `objectToArray($object)`: `$objectToArray`.
    #[must_use]
    fn object_to_array(&self, object: impl Into<Value>) -> Self {
        self.operate("objectToArray", vec![object.into()])
    }

    /// `regexFind($input, $regex, $options)`: `$regexFind`.
    /// `Value::Null` leaves out `options`.
    #[must_use]
    fn regex_find(
        &self,
        input: impl Into<Value>,
        regex: impl Into<Value>,
        options: impl Into<Value>,
    ) -> Self {
        self.operate(
            "regexFind",
            vec![input.into(), regex.into(), options.into()],
        )
    }

    /// `regexFindAll($input, $regex, $options)`: `$regexFindAll`.
    /// `Value::Null` leaves out `options`.
    #[must_use]
    fn regex_find_all(
        &self,
        input: impl Into<Value>,
        regex: impl Into<Value>,
        options: impl Into<Value>,
    ) -> Self {
        self.operate(
            "regexFindAll",
            vec![input.into(), regex.into(), options.into()],
        )
    }

    /// `regexMatch($input, $regex, $options)`: `$regexMatch`.
    /// `Value::Null` leaves out `options`.
    #[must_use]
    fn regex_match(
        &self,
        input: impl Into<Value>,
        regex: impl Into<Value>,
        options: impl Into<Value>,
    ) -> Self {
        self.operate(
            "regexMatch",
            vec![input.into(), regex.into(), options.into()],
        )
    }

    /// `replaceAll($input, $find, $replacement)`: `$replaceAll`.
    #[must_use]
    fn replace_all(
        &self,
        input: impl Into<Value>,
        find: impl Into<Value>,
        replacement: impl Into<Value>,
    ) -> Self {
        self.operate(
            "replaceAll",
            vec![input.into(), find.into(), replacement.into()],
        )
    }

    /// `replaceOne($input, $find, $replacement)`: `$replaceOne`.
    #[must_use]
    fn replace_one(
        &self,
        input: impl Into<Value>,
        find: impl Into<Value>,
        replacement: impl Into<Value>,
    ) -> Self {
        self.operate(
            "replaceOne",
            vec![input.into(), find.into(), replacement.into()],
        )
    }

    /// `round($number, $place)`: `$round`.
    #[must_use]
    fn round(&self, arguments: impl IntoArguments) -> Self {
        self.operate("round", arguments.into_arguments())
    }

    /// `trim($input, $chars)`: `$trim`.
    #[must_use]
    fn trim(&self, arguments: impl IntoArguments) -> Self {
        self.operate("trim", arguments.into_arguments())
    }

    /// `ltrim($input, $chars)`: `$ltrim`.
    #[must_use]
    fn ltrim(&self, arguments: impl IntoArguments) -> Self {
        self.operate("ltrim", arguments.into_arguments())
    }

    /// `rtrim($input, $chars)`: `$rtrim`.
    #[must_use]
    fn rtrim(&self, arguments: impl IntoArguments) -> Self {
        self.operate("rtrim", arguments.into_arguments())
    }

    /// `sin($expression)`: `$sin`.
    #[must_use]
    fn sin(&self, expression: impl Into<Value>) -> Self {
        self.operate("sin", vec![expression.into()])
    }

    /// `cos($expression)`: `$cos`.
    #[must_use]
    fn cos(&self, expression: impl Into<Value>) -> Self {
        self.operate("cos", vec![expression.into()])
    }

    /// `tan($expression)`: `$tan`.
    #[must_use]
    fn tan(&self, expression: impl Into<Value>) -> Self {
        self.operate("tan", vec![expression.into()])
    }

    /// `asin($expression)`: `$asin`.
    #[must_use]
    fn asin(&self, expression: impl Into<Value>) -> Self {
        self.operate("asin", vec![expression.into()])
    }

    /// `acos($expression)`: `$acos`.
    #[must_use]
    fn acos(&self, expression: impl Into<Value>) -> Self {
        self.operate("acos", vec![expression.into()])
    }

    /// `atan($expression)`: `$atan`.
    #[must_use]
    fn atan(&self, expression: impl Into<Value>) -> Self {
        self.operate("atan", vec![expression.into()])
    }

    /// `atan2($expression1, $expression2)`: `$atan2`.
    #[must_use]
    fn atan2(&self, expression1: impl Into<Value>, expression2: impl Into<Value>) -> Self {
        self.operate("atan2", vec![expression1.into(), expression2.into()])
    }

    /// `asinh($expression)`: `$asinh`.
    #[must_use]
    fn asinh(&self, expression: impl Into<Value>) -> Self {
        self.operate("asinh", vec![expression.into()])
    }

    /// `acosh($expression)`: `$acosh`.
    #[must_use]
    fn acosh(&self, expression: impl Into<Value>) -> Self {
        self.operate("acosh", vec![expression.into()])
    }

    /// `atanh($expression)`: `$atanh`.
    #[must_use]
    fn atanh(&self, expression: impl Into<Value>) -> Self {
        self.operate("atanh", vec![expression.into()])
    }

    /// `sinh($expression)`: `$sinh`.
    #[must_use]
    fn sinh(&self, expression: impl Into<Value>) -> Self {
        self.operate("sinh", vec![expression.into()])
    }

    /// `cosh($expression)`: `$cosh`.
    #[must_use]
    fn cosh(&self, expression: impl Into<Value>) -> Self {
        self.operate("cosh", vec![expression.into()])
    }

    /// `tanh($expression)`: `$tanh`.
    #[must_use]
    fn tanh(&self, expression: impl Into<Value>) -> Self {
        self.operate("tanh", vec![expression.into()])
    }

    /// `degreesToRadians($expression)`: `$degreesToRadians`.
    #[must_use]
    fn degrees_to_radians(&self, expression: impl Into<Value>) -> Self {
        self.operate("degreesToRadians", vec![expression.into()])
    }

    /// `radiansToDegrees($expression)`: `$radiansToDegrees`.
    #[must_use]
    fn radians_to_degrees(&self, expression: impl Into<Value>) -> Self {
        self.operate("radiansToDegrees", vec![expression.into()])
    }

    /// `convert($input, $to, $onError, $onNull)`: `$convert`.
    /// `Value::Null` leaves out `on_error` or `on_null`.
    #[must_use]
    fn convert(
        &self,
        input: impl Into<Value>,
        to: impl Into<Value>,
        on_error: impl Into<Value>,
        on_null: impl Into<Value>,
    ) -> Self {
        self.operate(
            "convert",
            vec![input.into(), to.into(), on_error.into(), on_null.into()],
        )
    }

    /// `isNumber($expression)`: `$isNumber`.
    #[must_use]
    fn is_number(&self, expression: impl Into<Value>) -> Self {
        self.operate("isNumber", vec![expression.into()])
    }
}
