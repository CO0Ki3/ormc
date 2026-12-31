package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

data class Line(val sku: String, val quantity: Int?)

/** Everything that changes rows. */
class Writes {
    fun insert(name: String, email: String?) = transaction { Customers.insert { it[Customers.name] = name; it[Customers.email] = email } }
    fun insertId(name: String) = transaction { Customers.insertAndGetId { it[Customers.name] = name }.value }
    fun insertGet(name: String) = transaction { Customers.insert { it[Customers.name] = name }[Customers.id].value }
    fun insertGetInfix(name: String) = transaction { (Customers.insert { it[Customers.name] = name } get Customers.id).value }
    fun insertThis(name: String) = transaction { Customers.insert { row -> row[this.name] = name; row[city] = "a" } }
    fun insertDefaults() = transaction { Reserved.insert { } }
    fun insertNothing() = transaction { Tags.insert { } }
    fun insertClientDefault(label: String) = transaction { Coupons.insert { it[Coupons.label] = label } }
    fun insertClientDefaultGiven() = transaction { Coupons.insert { it[label] = "a"; it[percent] = 5; it[owner] = 1 } }
    fun insertWithDefaults(buyer: Int) = transaction { Orders.insert { it[Orders.buyer] = buyer; it[total] = 5.toBigDecimal() } }
    fun insertSome(note: String?) = transaction { Orders.insert { it[buyer] = 1; it[total] = 5.toBigDecimal(); if (note != null) it[Orders.note] = note } }
    fun insertSequence() = transaction { Receipts.insert { it[order] = 1 } }
    fun insertExpression() = transaction { Stock.insert { it[sku] = "a"; it[amount] = wrapAsExpression<Int>(Stock.select(Stock.amount.max())) } }
    fun insertIgnore(sku: String) = transaction { Stock.insertIgnore { it[Stock.sku] = sku; it[amount] = 1 } }
    fun insertIgnoreId(name: String) = transaction { Customers.insertIgnoreAndGetId { it[Customers.name] = name } }
    fun insertQuery() = transaction { Stock.insert(OrderLines.select(OrderLines.sku, OrderLines.quantity, OrderLines.quantity)) }
    fun insertQueryColumns() = transaction { Stock.insert(OrderLines.select(OrderLines.sku, OrderLines.quantity), columns = listOf(Stock.sku, Stock.amount)) }
    fun insertQueryIgnore() = transaction { Stock.insertIgnore(OrderLines.select(OrderLines.sku, OrderLines.quantity), columns = listOf(Stock.sku, Stock.amount)) }
    fun batch(lines: List<String>) = transaction { Stock.batchInsert(lines) { this[Stock.sku] = it; this[Stock.amount] = 1 } }
    fun batchNamed(lines: List<String>) = transaction { Stock.batchInsert(lines) { sku -> this[Stock.sku] = sku; this[Stock.amount] = 1; this[Stock.shelf] = null } }
    fun batchIgnore(lines: List<String>) = transaction { Stock.batchInsert(lines, ignore = true, shouldReturnGeneratedValues = false) { this[Stock.sku] = it; this[Stock.amount] = 1 } }
    fun batchManyRows(lines: List<String>) = transaction { Stock.batchInsert(lines, useMultiRowValues = true) { this[Stock.sku] = it; this[Stock.amount] = 1 } }
    fun batchDefaults(labels: List<String>) = transaction { Coupons.batchInsert(labels) { this[Coupons.label] = it } }
    fun batchFixed() = transaction { Stock.batchInsert(listOf("a", "b")) { this[Stock.sku] = it; this[Stock.amount] = 1 } }
    fun update(id: Int, note: String?) = transaction { Orders.update({ Orders.id eq id }) { it[Orders.note] = note } }
    fun updateTwo(id: Int) = transaction { Orders.update({ Orders.id eq id }) { it[note] = "a"; it[status] = Status.PAID } }
    fun updateAll() = transaction { Orders.update { it[isOpen] = false } }
    fun updateSome(id: Int, note: String?, status: Status?) = transaction {
        Orders.update({ Orders.id eq id }) {
            it[isOpen] = true
            if (note != null) it[Orders.note] = note
            status?.let { s -> it[Orders.status] = s }
        }
    }
    fun updateWhere(id: Int) = transaction { Orders.update(where = { (Orders.id eq id) and (Orders.isOpen eq true) }) { it[status] = Status.SENT } }
    fun updateExpression(sku: String) = transaction { Stock.update({ Stock.sku eq sku }) { it[amount] = amount - 1 } }
    fun updateLambda(sku: String) = transaction { Stock.update({ Stock.sku eq sku }) { it.update(amount) { amount + 1 } } }
    fun updateFromColumn() = transaction { Stock.update { it[shelf] = amount } }
    fun updateQuery(id: Int) = transaction { Orders.update({ Orders.id eq id }) { it[total] = OrderLines.select(OrderLines.price.sum()).where { OrderLines.order eq Orders.id } } }
    fun updateTwice(id: Int) = transaction { Orders.update({ Orders.id eq id }) { it[note] = "a"; it[status] = Status.NEW; it[note] = "b" } }
    fun updateLimited() = transaction { Orders.update({ Orders.isOpen eq true }, limit = 5) { it[isOpen] = false } }
    fun updateJoin() = transaction { (Orders innerJoin Customers).update({ Customers.city eq "a" }) { it[Orders.note] = "a" } }
    fun updateJoinTwo() = transaction { Orders.join(Customers, JoinType.INNER, Orders.buyer, Customers.id).update({ Customers.city eq "a" }) { it[Orders.note] = Customers.name; it[Orders.isOpen] = true } }
    fun delete(id: Int) = transaction { Orders.deleteWhere { Orders.id eq id } }
    fun deleteThis(id: Int) = transaction { Orders.deleteWhere { this.id eq id } }
    fun deleteMany(ids: List<Int>) = transaction { Orders.deleteWhere { Orders.id inList ids } }
    fun deleteLimited() = transaction { Orders.deleteWhere(limit = 5) { isOpen eq false } }
    fun deleteAll() = transaction { Orders.deleteAll() }
    fun deleteIgnore() = transaction { Orders.deleteIgnoreWhere { Orders.id eq 1 } }
    fun deleteJoin() = transaction { (OrderLines innerJoin Orders).delete(OrderLines) { Orders.isOpen eq false } }
    fun upsert(sku: String) = transaction { Stock.upsert { it[Stock.sku] = sku; it[amount] = 1 } }
    fun upsertUpdate(sku: String) = transaction { Stock.upsert(onUpdate = { it[Stock.amount] = Stock.amount + 1 }) { it[Stock.sku] = sku; it[amount] = 1 } }
    fun upsertInsertValue(sku: String) = transaction { Stock.upsert(onUpdate = { it[Stock.amount] = Stock.amount + insertValue(Stock.amount) }) { it[Stock.sku] = sku; it[amount] = 1 } }
    fun upsertExclude(sku: String) = transaction { Stock.upsert(onUpdateExclude = listOf(Stock.shelf)) { it[Stock.sku] = sku; it[amount] = 1; it[shelf] = 2 } }
    fun upsertKey(iso: String) = transaction { Countries.upsert(Countries.title) { it[id] = iso; it[title] = "a" } }
    fun upsertUnique(iso: String) = transaction { Countries.upsert { it[id] = iso; it[title] = "a" } }
    fun upsertWhere(sku: String) = transaction { Stock.upsert(where = { Stock.amount less 5 }) { it[Stock.sku] = sku; it[amount] = 1 } }
    fun upsertOnlyKey(sku: String) = transaction { Stock.upsert { it[Stock.sku] = sku } }
    fun batchUpsert(lines: List<String>) = transaction { Stock.batchUpsert(lines) { this[Stock.sku] = it; this[Stock.amount] = 1 } }
    fun replace(sku: String) = transaction { Stock.replace { it[Stock.sku] = sku; it[amount] = 1 } }
    fun batchReplace(lines: List<String>) = transaction { Stock.batchReplace(lines) { this[Stock.sku] = it; this[Stock.amount] = 1 } }
    fun insertReturning(name: String) = transaction { Customers.insertReturning(listOf(Customers.id)) { it[Customers.name] = name }.toList() }
    fun insertReturningAll(name: String) = transaction { Customers.insertReturning { it[Customers.name] = name }.toList() }
    fun updateReturning(id: Int) = transaction { Orders.updateReturning(listOf(Orders.id, Orders.note), { Orders.id eq id }) { it[note] = "a" }.toList() }
    fun deleteReturning(id: Int) = transaction { Orders.deleteReturning(listOf(Orders.note)) { Orders.id eq id }.toList() }
    fun upsertReturning(sku: String) = transaction { Stock.upsertReturning { it[Stock.sku] = sku; it[amount] = 1 }.toList() }
    fun ofObject(line: Line) = transaction { Stock.insert { it[sku] = line.sku; it[amount] = line.quantity ?: 0 } }
    fun mapped(line: Line) = transaction { Stock.insert { it.set(line) } }
    private fun UpdateBuilder<*>.set(line: Line) { this[Stock.sku] = line.sku; this[Stock.amount] = 2 }
    fun either(id: Int?) = transaction {
        if (id == null) Customers.insertAndGetId { it[name] = "a" }.value
        else { Customers.update({ Customers.id eq id }) { it[name] = "a" }; id }
    }
    fun findOrInsert(name: String) = transaction {
        val row = Customers.select(Customers.id).where { Customers.name eq name }.singleOrNull()
        row?.get(Customers.id)?.value ?: Customers.insertAndGetId { it[Customers.name] = name }.value
    }
    fun eachInLoop(names: List<String>) = transaction { names.forEach { n -> Customers.insert { it[name] = n } } }
}

private typealias UpdateBuilder<T> = org.jetbrains.exposed.v1.core.statements.UpdateBuilder<T>
