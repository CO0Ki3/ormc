package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

/** Conditions that the code puts together, line by line. */
class Search {
    fun andWhere(status: Status?, buyer: Int?) = transaction {
        val query = Orders.select(Orders.id)
        status?.let { query.andWhere { Orders.status eq it } }
        if (buyer != null) query.andWhere { Orders.buyer eq buyer }
        query.orderBy(Orders.placedAt to SortOrder.DESC).limit(10).toList()
    }
    fun afterWhere(status: Status?) = transaction {
        val query = Orders.select(Orders.id).where { Orders.isOpen eq true }
        if (status != null) query.andWhere { Orders.status eq status }
        query.toList()
    }
    fun orWhere(status: Status?, buyer: Int?) = transaction {
        val query = Orders.select(Orders.id)
        status?.let { query.orWhere { Orders.status eq it } }
        buyer?.let { query.orWhere { Orders.buyer eq it } }
        query.toList()
    }
    fun mixed(status: Status?) = transaction {
        val query = Orders.select(Orders.id).where { (Orders.id eq 1) or (Orders.id eq 2) }
        if (status != null) query.andWhere { Orders.status eq status }
        query.toList()
    }
    fun variable(status: Status?, note: String?) = transaction {
        var where: Op<Boolean> = Op.TRUE
        if (status != null) where = where and (Orders.status eq status)
        if (note != null) where = where and (Orders.note like "%$note%")
        Orders.select(Orders.id).where(where).toList()
    }
    fun started(status: Status?, note: String?) = transaction {
        var where: Op<Boolean> = Orders.isOpen eq true
        status?.let { where = where and (Orders.status eq it) }
        note?.let { where = where.and { Orders.note eq it } }
        Orders.select(Orders.id).where { where }.toList()
    }
    fun compound(status: Status?, note: String?) = transaction {
        val all = mutableListOf<Op<Boolean>>()
        if (status != null) all += Orders.status eq status
        if (note != null) all.add(Orders.note eq note)
        val query = Orders.select(Orders.id)
        if (all.isNotEmpty()) query.where { all.compoundAnd() }
        query.toList()
    }
    fun compoundOr(status: Status?, note: String?) = transaction {
        val all = listOfNotNull(status?.let { Orders.status eq it }, note?.let { Orders.note eq it })
        if (all.isEmpty()) Orders.select(Orders.id).toList() else Orders.select(Orders.id).where { all.compoundOr() }.toList()
    }
    fun reduced(status: Status?, note: String?) = transaction {
        val all = listOfNotNull(Orders.isOpen eq true, status?.let { Orders.status eq it }, note?.let { Orders.note eq it })
        Orders.select(Orders.id).where { all.reduce { a, b -> a and b } }.toList()
    }
    fun folded(status: Status?) = transaction {
        val all = listOfNotNull(status?.let { Orders.status eq it }, Orders.isOpen eq true)
        Orders.select(Orders.id).where { all.fold(Op.TRUE as Op<Boolean>) { a, b -> a and b } }.toList()
    }
    fun adjusted(status: Status?) = transaction {
        val query = Orders.select(Orders.id).where { Orders.isOpen eq true }
        if (status != null) query.adjustWhere { (this ?: Op.TRUE) and (Orders.status eq status) }
        query.toList()
    }
    fun chosen(byStatus: Boolean) = transaction {
        val where = if (byStatus) Orders.status eq Status.NEW else Orders.isOpen eq false
        Orders.select(Orders.id).where { where }.toList()
    }
    fun chosenIn(byStatus: Boolean) = transaction {
        Orders.select(Orders.id).where { if (byStatus) (Orders.status eq Status.NEW) and (Orders.id greater 1) else Op.TRUE }.toList()
    }
    fun chosenByWhen(sort: String) = transaction {
        val by = when (sort) {
            "a" -> Orders.placedAt
            "b" -> Orders.total
            else -> Orders.id
        }
        Orders.select(Orders.id).orderBy(by to if (sort == "b") SortOrder.DESC else SortOrder.ASC).toList()
    }
    fun loop(names: List<String>) = transaction {
        val query = Customers.select(Customers.id)
        for (name in names) query.andWhere { Customers.name like "%$name%" }
        query.toList()
    }
    fun loopVariable(names: List<String>) = transaction {
        var where: Op<Boolean> = Customers.city eq "a"
        names.forEach { where = where or (Customers.name eq it) }
        Customers.select(Customers.id).where { where }.toList()
    }
    fun mapped(names: List<String>) = transaction {
        if (names.isEmpty()) return@transaction emptyList()
        Customers.select(Customers.id).where { names.map { Customers.name like "$it%" }.compoundOr() }.toList()
    }
    fun optionalLimit(limit: Int?) = transaction {
        val query = Orders.select(Orders.id)
        limit?.let { query.limit(it) }
        query.toList()
    }
    fun optionalOrder(newest: Boolean) = transaction {
        Orders.select(Orders.id).let { if (newest) it.orderBy(Orders.id, SortOrder.DESC) else it }.toList()
    }
    fun counted(status: Status?) = transaction {
        val query = Orders.select(Orders.id)
        status?.let { query.andWhere { Orders.status eq it } }
        query.count() to query.orderBy(Orders.id).limit(5).map { it[Orders.id].value }
    }
    fun helper(status: Status?) = transaction { Orders.select(Orders.id).where { isOpen(status) }.toList() }
    private fun isOpen(status: Status?): Op<Boolean> {
        val open = Orders.isOpen eq true
        return if (status == null) open else open and (Orders.status eq status)
    }
    fun extension(status: Status?) = transaction { Orders.select(Orders.id).having(status).toList() }
    private fun Query.having(status: Status?): Query = apply { if (status != null) andWhere { Orders.status eq status } }
}
