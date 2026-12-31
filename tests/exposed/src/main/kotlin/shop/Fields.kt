package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.javatime.*
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

/** One expression in each. */
class Fields {
    private fun get(of: () -> Expression<*>) = transaction { Orders.select(of()).toList() }

    fun count() = get { Orders.id.count() }
    fun countDistinct() = get { Orders.buyer.countDistinct() }
    fun sum() = get { Orders.total.sum() }
    fun avg() = get { Orders.total.avg() }
    fun min() = get { Orders.placedAt.min() }
    fun max() = get { Orders.id.max() }
    fun stdDev() = get { Orders.total.stdDevPop() }
    fun variance() = get { Orders.total.varSamp() }
    fun lower() = get { Orders.note.lowerCase() }
    fun upper() = get { Orders.note.upperCase() }
    fun trim() = get { Orders.note.trim() }
    fun length() = get { Orders.note.charLength() }
    fun substring() = get { Orders.note.substring(1, 3) }
    fun locate() = get { Orders.note.locate("a") }
    fun concat() = get { concat(Orders.note, stringLiteral("-"), Orders.id) }
    fun concatWith() = get { concat(" ", listOf(Orders.note, Orders.status)) }
    fun textPlus() = transaction { Customers.select(Customers.name + "!").toList() }
    fun textPlusColumn() = transaction { Customers.select(Customers.name + Customers.name).toList() }
    fun groupConcat() = get { Orders.note.groupConcat(", ") }
    fun groupConcatOrdered() = get { Orders.note.groupConcat(",", true, Orders.note to SortOrder.DESC) }
    fun coalesce() = get { coalesce(Orders.note, stringLiteral("a")) }
    fun coalesceThree() = get { coalesce(Orders.note, Orders.note, stringParam("a")) }
    fun plus() = get { Orders.total + 1.toBigDecimal() }
    fun plusColumn() = get { Orders.total + Orders.total }
    fun minus() = get { Orders.total - 1.toBigDecimal() }
    fun times() = get { Orders.total * Orders.total }
    fun div() = get { Orders.total / 2.toBigDecimal() }
    fun rem() = transaction { Stock.select(Stock.amount % 2).toList() }
    fun mod() = transaction { Stock.select(Stock.amount mod 2).toList() }
    fun nested() = transaction { Stock.select((Stock.amount + 1) * 2).toList() }
    fun nestedSum() = transaction { OrderLines.select((OrderLines.price * OrderLines.price).sum()).toList() }
    fun bits() = transaction { Stock.select(Stock.amount bitwiseAnd 1, Stock.amount bitwiseOr 2, Stock.amount bitwiseXor 3).toList() }
    fun case() = get { Case().When(Orders.id eq 1, stringLiteral("a")).Else(stringLiteral("b")) }
    fun caseTwo() = get { Case().When(Orders.id less 1, intLiteral(1)).When(Orders.id greater 5, intLiteral(2)).Else(intLiteral(0)) }
    fun caseOf() = transaction { Stock.select(case(Stock.amount).When(1, stringLiteral("a")).Else(stringLiteral("b"))).toList() }
    fun caseSum() = get { Sum(Case().When(Orders.isOpen eq true, intLiteral(1)).Else(intLiteral(0)), IntegerColumnType()) }
    fun cast() = get { Orders.id.castTo<String>(VarCharColumnType(10)) }
    fun castNumber() = get { Orders.note.castTo<Int>(IntegerColumnType()) }
    fun castText() = get { Orders.id.castTo<String>(TextColumnType()) }
    fun random() = transaction { Orders.select(Orders.id).orderBy(Random()).limit(1).toList() }
    fun date() = get { Orders.placedAt.date() }
    fun year() = get { Orders.placedAt.year() }
    fun month() = get { Orders.placedAt.month() }
    fun day() = get { Orders.placedAt.day() }
    fun hour() = get { Orders.placedAt.hour() }
    fun now() = get { CurrentDateTime }
    fun today() = get { CurrentDate }
    fun timestamp() = get { CurrentTimestamp }
    fun custom() = get { CustomFunction("GREATEST", IntegerColumnType(), Orders.id, intParam(1)) }
    fun customText() = get { CustomStringFunction("REPLACE", Orders.note, stringParam("a"), stringLiteral("b")) }
    fun customLong() = get { CustomLongFunction("FLOOR", Orders.total) }
    fun function() = get { Orders.note.function("SOUNDEX") }
    fun operator() = transaction { Stock.select(CustomOperator<Int>("<<", IntegerColumnType(), Stock.amount, intParam(1))).toList() }
    fun query() = get { wrapAsExpression<Int>(OrderLines.select(OrderLines.quantity.sum()).where { OrderLines.order eq Orders.id }) }
    fun queryAliased() = get { wrapAsExpression<Int>(OrderLines.select(OrderLines.quantity.sum()).where { OrderLines.order eq Orders.id }).alias("amount") }
    fun condition() = get { Orders.id greater 5 }
    fun rowNumber() = get { RowNumber().over().partitionBy(Orders.buyer).orderBy(Orders.placedAt, SortOrder.DESC) }
    fun rowNumberAll() = get { RowNumber().over() }
    fun rankOrdered() = get { Rank().over().orderBy(Orders.total) }
    fun sumOver() = get { Orders.total.sum().over().partitionBy(Orders.buyer) }
    fun lagOver() = get { Orders.total.lag().over().orderBy(Orders.id) }
    fun rows() = get { Orders.total.sum().over().orderBy(Orders.id).rows(WindowFrameBound.unboundedPreceding(), WindowFrameBound.currentRow()) }
    fun literals() = transaction { Orders.select(booleanLiteral(true), longLiteral(5), stringLiteral("a'b"), decimalLiteral("1.50".toBigDecimal())).toList() }
    fun intSum() = transaction { OrderLines.select(OrderLines.quantity.sum()).toList() }
    fun nullValue() = get { Op.nullOp<String>() }
    fun ownFunction() = get { Greatest(Orders.id, Orders.buyer) }
}

private class Greatest(val a: Expression<*>, val b: Expression<*>) : org.jetbrains.exposed.v1.core.Function<Int>(IntegerColumnType()) {
    override fun toQueryBuilder(queryBuilder: QueryBuilder) = queryBuilder { append("GREATEST(", a, ", ", b, ")") }
}
