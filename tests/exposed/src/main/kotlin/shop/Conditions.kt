package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

/** One condition in each. */
class Conditions {
    private fun find(where: () -> Op<Boolean>) = transaction { Orders.select(Orders.id).where(where()).toList() }

    fun eq() = find { Orders.id eq 1 }
    fun eqNull() = find { Orders.note eq null }
    fun eqMaybe(note: String?) = find { Orders.note eq note }
    fun neq() = find { Orders.id neq 1 }
    fun neqNull() = find { Orders.note neq null }
    fun neqMaybe(note: String?) = find { Orders.note neq note }
    fun less() = find { Orders.id less 1 }
    fun lessEq() = find { Orders.id lessEq 1 }
    fun greater() = find { Orders.id greater 1 }
    fun greaterEq() = find { Orders.id greaterEq 1 }
    fun between() = find { Orders.id.between(1, 5) }
    fun columns() = find { Orders.id eq Orders.buyer }
    fun isNull() = find { Orders.note.isNull() }
    fun isNotNull() = find { Orders.note.isNotNull() }
    fun isNullOrEmpty() = find { Orders.note.isNullOrEmpty() }
    fun like() = find { Orders.note like "a%" }
    fun likeText(text: String) = find { Orders.note like "%$text%" }
    fun notLike() = find { Orders.note notLike "a%" }
    fun likeEscaped() = find { Orders.note like LikePattern("a!_%", '!') }
    fun likeLower(text: String) = find { Orders.note.lowerCase() like "%${text.lowercase()}%" }
    fun regexp() = find { Orders.note regexp "^a" }
    fun regexpAnyCase() = find { Orders.note.regexp(stringParam("^a"), false) }
    fun match() = find { Orders.note match "a" }
    fun inList(ids: List<Int>) = find { Orders.id inList ids }
    fun notInList(ids: List<Int>) = find { Orders.id notInList ids }
    fun inKnown() = find { Orders.status inList listOf(Status.NEW, Status.PAID) }
    fun inOne() = find { Orders.status inList listOf(Status.NEW) }
    fun inNone() = find { Orders.status inList emptyList() }
    fun notInNone() = find { Orders.status notInList emptyList() }
    fun inQuery() = find { Orders.buyer inSubQuery Customers.select(Customers.id).where { Customers.city eq "a" } }
    fun notInQuery() = find { Orders.buyer notInSubQuery Customers.select(Customers.id) }
    fun eqQuery() = find { Orders.id eqSubQuery Orders.select(Orders.id.max()) }
    fun lessQuery() = find { Orders.id lessSubQuery Orders.select(Orders.id.max()) }
    fun exists() = find { exists(OrderLines.selectAll().where { OrderLines.order eq Orders.id }) }
    fun notExists() = find { notExists(OrderLines.select(OrderLines.sku).where { OrderLines.order eq Orders.id }) }
    fun and() = find { (Orders.id eq 1) and (Orders.note eq "a") }
    fun andThree() = find { (Orders.id eq 1) and (Orders.note eq "a") and (Orders.isOpen eq true) }
    fun andRight() = find { (Orders.id eq 1) and ((Orders.note eq "a") and (Orders.isOpen eq true)) }
    fun or() = find { (Orders.id eq 1) or (Orders.note eq "a") }
    fun mixed() = find { (Orders.id eq 1) and ((Orders.note eq "a") or (Orders.note.isNull())) }
    fun mixedLeft() = find { (Orders.id eq 1) or (Orders.id eq 2) and (Orders.note eq "a") }
    fun andLambda() = find { (Orders.id eq 1).and { Orders.note eq "a" } }
    fun orLambda() = find { (Orders.id eq 1).or { Orders.note eq "a" } }
    fun not() = find { not(Orders.id eq 1) }
    fun notAnd() = find { not((Orders.id eq 1) and (Orders.note eq "a")) }
    fun andNot() = find { (Orders.id eq 1).andNot { Orders.note eq "a" } }
    fun andMaybe(note: String?) = find { (Orders.id eq 1) andIfNotNull note?.let { Orders.note eq it } }
    fun orMaybe(note: String?) = find { (Orders.id eq 1) orIfNotNull note?.let { Orders.note eq it } }
    fun bool() = find { Orders.isOpen eq true }
    fun boolColumn() = find { Orders.isOpen and (Orders.id eq 1) }
    fun boolOnly() = find { Op.TRUE and Orders.isOpen }
    fun always() = find { Op.TRUE }
    fun never() = find { Op.FALSE }
    fun alwaysAnd() = find { Op.TRUE and (Orders.id eq 1) }
    fun distinctFrom() = find { Orders.note isDistinctFrom "a" }
    fun notDistinctFrom() = find { Orders.note isNotDistinctFrom "a" }
    fun enums(status: Status) = find { Orders.status eq status }
    fun literal() = find { Orders.id eq intLiteral(1) }
    fun textLiteral() = find { Orders.note eq stringLiteral("it's") }
    fun parameter() = find { Orders.id eq intParam(1) }
    fun flag() = transaction { Stock.select(Stock.sku).where { Stock.amount hasFlag 1 }.toList() }
    fun compared() = find { (Orders.id less 5) eq (Orders.id greater 1) }
    fun anyOf() = find { Orders.id eq anyFrom(Orders.select(Orders.id)) }
    fun function() = find { Orders.note.lowerCase() eq "a" }
    fun computed() = find { (Orders.total * 2.toBigDecimal()) greater Orders.total }
    fun ofReference() = find { Orders.buyer eq 1 }
    fun ofReferenceMaybe(owner: Int?) = transaction { Coupons.select(Coupons.id).where { Coupons.owner eq owner }.toList() }
}
