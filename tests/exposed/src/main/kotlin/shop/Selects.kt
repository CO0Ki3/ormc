package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.vendors.ForUpdateOption
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

/** Queries, clause by clause. */
class Selects {
    fun all() = transaction { Orders.selectAll().toList() }
    fun byId(id: Int) = transaction { Orders.selectAll().where { Orders.id eq id }.singleOrNull() }
    fun some() = transaction { Orders.select(Orders.id, Orders.status).map { it[Orders.status] } }
    fun ofList() = transaction { Orders.select(listOf(Orders.id, Orders.total)).toList() }
    fun allButOne() = transaction { Orders.select(Orders.columns - Orders.note).toList() }
    fun twice() = transaction { Orders.select(Orders.id, Orders.id).toList() }
    fun conditionAsValue(id: Int) = transaction { Orders.selectAll().where(Orders.id eq id).toList() }
    fun distinct() = transaction { Orders.select(Orders.status).withDistinct().toList() }
    fun ordered() = transaction { Orders.select(Orders.id).orderBy(Orders.placedAt, SortOrder.DESC).toList() }
    fun orderedByOne() = transaction { Orders.select(Orders.id).orderBy(Orders.placedAt).toList() }
    fun orderedByTwo() = transaction { Orders.select(Orders.id).orderBy(Orders.status to SortOrder.ASC, Orders.id to SortOrder.DESC).toList() }
    fun orderedTwice() = transaction { Orders.select(Orders.id).orderBy(Orders.status).orderBy(Orders.id, SortOrder.DESC).toList() }
    fun nullsFirst() = transaction { Orders.select(Orders.id).orderBy(Orders.note to SortOrder.ASC_NULLS_FIRST).toList() }
    fun nullsLast() = transaction { Orders.select(Orders.id).orderBy(Orders.note to SortOrder.DESC_NULLS_LAST).toList() }
    fun nullsLastUp() = transaction { Orders.select(Orders.id).orderBy(Orders.note to SortOrder.ASC_NULLS_LAST).toList() }
    fun nullsFirstDown() = transaction { Orders.select(Orders.id).orderBy(Orders.note to SortOrder.DESC_NULLS_FIRST).toList() }
    fun limited() = transaction { Orders.select(Orders.id).limit(10).toList() }
    fun paged(page: Int) = transaction { Orders.select(Orders.id).orderBy(Orders.id).limit(20).offset(40).toList() }
    fun offsetZero() = transaction { Orders.select(Orders.id).limit(20).offset(0).toList() }
    fun limitTwice() = transaction { Orders.select(Orders.id).limit(20).limit(5).toList() }
    fun counted() = transaction { Orders.selectAll().count() }
    fun countedSome(id: Int) = transaction { Orders.selectAll().where { Orders.id greater id }.orderBy(Orders.id).count() }
    fun countedDistinct() = transaction { Orders.select(Orders.status).withDistinct().count() }
    fun countedGroups() = transaction { Orders.select(Orders.status, Orders.total.sum()).groupBy(Orders.status).count() }
    fun countedPage() = transaction { Orders.select(Orders.id).limit(5).count() }
    fun isEmpty(id: Int) = transaction { Orders.selectAll().where { Orders.id eq id }.empty() }
    fun isThere(id: Int) = transaction { !Orders.selectAll().where { Orders.id eq id }.empty() }
    fun any(id: Int) = transaction { Orders.selectAll().where { Orders.id eq id }.any() }
    fun first(id: Int) = transaction { Orders.selectAll().where { Orders.id eq id }.firstOrNull() }
    fun forEach() = transaction { Orders.select(Orders.id).forEach { it[Orders.id].value } }
    fun loop() = transaction { for (row in Orders.select(Orders.id)) row[Orders.id] }
    fun grouped() = transaction { Orders.select(Orders.status, Orders.id.count()).groupBy(Orders.status).toList() }
    fun having() = transaction { Orders.select(Orders.status, Orders.total.sum()).groupBy(Orders.status, Orders.buyer).having { Orders.total.sum() greater 10.toBigDecimal() }.toList() }
    fun havingAndMore() = transaction {
        Orders.select(Orders.status).groupBy(Orders.status).having { Orders.id.count() greater 1L }.andHaving { Orders.total.max() less 9.toBigDecimal() }.orHaving { Orders.total.min() eq 3.toBigDecimal() }.toList()
    }
    fun locked(id: Int) = transaction { Orders.selectAll().where { Orders.id eq id }.forUpdate().toList() }
    fun notLocked() = transaction { Orders.select(Orders.id).forUpdate().notForUpdate().toList() }
    fun skipsLockedMySql() = transaction { Orders.select(Orders.id).forUpdate(ForUpdateOption.MySQL.ForUpdate(ForUpdateOption.MySQL.MODE.SKIP_LOCKED)).toList() }
    fun skipsLockedPostgres() = transaction { Orders.select(Orders.id).forUpdate(ForUpdateOption.PostgreSQL.ForUpdate(ForUpdateOption.PostgreSQL.MODE.SKIP_LOCKED, Orders)).toList() }
    fun shared() = transaction { Orders.select(Orders.id).forUpdate(ForUpdateOption.PostgreSQL.ForShare).toList() }
    fun withComment() = transaction { Orders.select(Orders.id).comment("report").toList() }
    fun fetchSize() = transaction { Orders.select(Orders.id).fetchSize(100).toList() }
    fun batched() = transaction { Orders.select(Orders.id, Orders.note).fetchBatchedResults(50).forEach { it.toList() } }
    fun countColumn() = transaction { val count = Orders.id.count(); Orders.select(count).single()[count] }
    fun maxOf() = transaction { Orders.select(Orders.id.max()).singleOrNull()?.get(Orders.id.max()) }
    fun withoutTable() = transaction { select(intLiteral(1)).toList() }
    fun adjusted() = transaction { Orders.selectAll().adjustSelect { select(Orders.id) }.toList() }
    fun adjustedTables() = transaction { Orders.selectAll().adjustColumnSet { innerJoin(Customers) }.toList() }
    fun copied(id: Int) = transaction {
        val all = Orders.select(Orders.id)
        val some = all.copy().where { Orders.id eq id }
        all.toList() + some.toList()
    }
    fun tableAsValue() = transaction { val table = Orders; table.selectAll().where { table.status eq Status.NEW }.toList() }
    fun dual() = transaction { Table.Dual.select(stringLiteral("a")).toList() }
}

/** Several tables. */
class Joins {
    fun inner() = transaction { (Orders innerJoin Customers).selectAll().toList() }
    fun left() = transaction { (Customers leftJoin Orders).select(Customers.name, Orders.id).toList() }
    fun right() = transaction { (Customers rightJoin Orders).select(Customers.name, Orders.id).toList() }
    fun full() = transaction { (Customers fullJoin Orders).select(Customers.name, Orders.id).toList() }
    fun cross() = transaction { (Customers crossJoin Tags).select(Customers.name, Tags.label).toList() }
    fun three() = transaction { (Orders innerJoin Customers innerJoin OrderLines).select(Customers.name, OrderLines.sku).toList() }
    fun linked() = transaction { (Orders innerJoin OrderTags innerJoin Tags).select(Orders.id, Tags.label).toList() }
    fun on() = transaction { Orders.join(Customers, JoinType.LEFT, Orders.buyer, Customers.id).select(Orders.id, Customers.name).toList() }
    fun onNamed() = transaction { Orders.join(Customers, JoinType.INNER, onColumn = Orders.buyer, otherColumn = Customers.id).select(Orders.id).toList() }
    fun onCondition() = transaction {
        Orders.join(OrderLines, JoinType.LEFT, additionalConstraint = { (OrderLines.order eq Orders.id) and (OrderLines.quantity greater 1) }).select(Orders.id).toList()
    }
    fun onBoth() = transaction {
        Orders.join(OrderLines, JoinType.INNER, Orders.id, OrderLines.order) { OrderLines.quantity greater 1 }.select(Orders.id).toList()
    }
    fun onLambdas() = transaction { Orders.innerJoin(Stock, { note }, { sku }).select(Orders.id, Stock.amount).toList() }
    fun leftOnLambdas() = transaction { Orders.leftJoin(Customers, { buyer }, { Customers.id }).select(Orders.id).toList() }
    fun leftWithMore() = transaction { Orders.leftJoin(Customers, { buyer }, { Customers.id }) { Customers.city eq "a" }.select(Orders.id).toList() }
    fun aliased() = transaction {
        val o = Orders.alias("o")
        o.select(o[Orders.id], o[Orders.status]).where { o[Orders.id] eq 1 }.orderBy(o[Orders.placedAt]).toList()
    }
    fun aliasedAll() = transaction { Orders.alias("o").selectAll().toList() }
    fun withItself() = transaction {
        val parents = ReviewsTable.alias("parents")
        ReviewsTable.join(parents, JoinType.LEFT, ReviewsTable.parent, parents[ReviewsTable.id]).select(ReviewsTable.text, parents[ReviewsTable.text]).toList()
    }
    fun twiceTheSame() = transaction {
        val a = Customers.alias("a")
        val b = Customers.alias("b")
        a.crossJoin(b).select(a[Customers.name], b[Customers.name]).where { a[Customers.city] eq b[Customers.city] }.toList()
    }
    fun aliasedField() = transaction {
        val sum = Orders.total.sum().alias("total_sum")
        Orders.select(Orders.buyer, sum).groupBy(Orders.buyer).orderBy(sum, SortOrder.DESC).toList()
    }
    fun aliasedColumn() = transaction { val n = Customers.name.alias("n"); Customers.select(n).groupBy(n).orderBy(n to SortOrder.ASC).toList() }
    fun subquery() = transaction {
        val sums = Orders.select(Orders.buyer, Orders.total.sum().alias("s")).groupBy(Orders.buyer).alias("sums")
        Customers.join(sums, JoinType.INNER, Customers.id, sums[Orders.buyer]).select(Customers.name, sums[Orders.buyer]).toList()
    }
    fun subqueryField() = transaction {
        val sum = Orders.total.sum().alias("s")
        val sums = Orders.select(Orders.buyer, sum).groupBy(Orders.buyer).alias("sums")
        Customers.join(sums, JoinType.LEFT, Customers.id, sums[Orders.buyer]).select(Customers.name, sums[sum]).where { sums[sum] greater 5.toBigDecimal() }.toList()
    }
    fun fromSubquery() = transaction {
        val newest = Orders.select(Orders.id, Orders.status).orderBy(Orders.id, SortOrder.DESC).limit(5).alias("newest")
        newest.selectAll().where { newest[Orders.status] eq Status.PAID }.toList()
    }
    fun joinQuery() = transaction {
        Customers.joinQuery(on = { it[Orders.buyer] eq Customers.id }) { Orders.select(Orders.buyer).where { Orders.isOpen eq true } }.select(Customers.name).toList()
    }
    fun optional(city: String?) = transaction {
        var from: ColumnSet = Orders
        if (city != null) from = from.innerJoin(Customers, { Orders.buyer }, { Customers.id })
        val query = from.select(Orders.id)
        if (city != null) query.andWhere { Customers.city eq city }
        query.toList()
    }
    fun ofJoin() = transaction { Customers.innerJoin(Orders.innerJoin(OrderLines)).select(Customers.name).toList() }
    fun counted() = transaction { (Orders innerJoin Customers).selectAll().count() }
    fun countedDistinct() = transaction { (Orders innerJoin Customers).select(Orders.id, Customers.id).withDistinct().count() }
    fun lines(id: Int) = transaction { (OrderLines leftJoin Orders).selectAll().where { OrderLines.order eq id }.toList() }
}

/** Several queries in one. */
class Unions {
    fun union() = transaction { Orders.select(Orders.id).where { Orders.isOpen eq true }.union(Coupons.select(Coupons.percent)).toList() }
    fun unionAll() = transaction { Orders.select(Orders.id).unionAll(Orders.select(Orders.id)).orderBy(Orders.id to SortOrder.ASC).limit(3).toList() }
    fun ofFunctions() = transaction { Orders.select(Orders.id.max()).union(Orders.select(Orders.id.min())).toList() }
    fun withLimits() = transaction { Orders.select(Orders.id).limit(1).union(Orders.select(Orders.id).orderBy(Orders.id).limit(2)).toList() }
    fun counted() = transaction { Orders.select(Orders.id).union(Tags.select(Tags.id)).count() }
    fun aliased() = transaction { val all = Orders.select(Orders.id).union(Tags.select(Tags.id)).alias("all_ids"); all.selectAll().toList() }
    fun three() = transaction { Orders.select(Orders.id).union(Tags.select(Tags.id)).union(Customers.select(Customers.id)).toList() }
}
