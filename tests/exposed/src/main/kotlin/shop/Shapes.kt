package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

/** A name that is a word of SQL, which comes from the object. */
object UserTable : Table() {
    val id = integer("id").autoIncrement()
    val name = varchar("name", 50)
    override val primaryKey = PrimaryKey(id)

    fun insert(name: String) = insert { it[UserTable.name] = name }
    fun rename(id: Int, name: String) = update({ UserTable.id eq id }) { it[UserTable.name] = name }
}

object Visits : Table("visits") {
    val id = long("id").autoIncrement()
    val user = integer("user_id").references(UserTable.id)
    val place = (varchar("place", 50) references Stock.sku).nullable()
    override val primaryKey = PrimaryKey(id)
}

class Matches(a: Expression<*>, b: Expression<*>) : ComparisonOp(a, b, "~")
class Stars(a: Expression<*>) : CustomFunction<Int>("STARS", IntegerColumnType(), a)

infix fun ExpressionWithColumnType<out String?>.matches(text: String) = Matches(this, stringParam(text))

/** Code around the statements that is easy to lose. */
class Shapes {
    fun ownInsert(name: String) = transaction { UserTable.insert(name) }
    fun ownUpdate(id: Int, name: String) = transaction { UserTable.rename(id, name) }
    fun ownNames() = transaction { UserTable.selectAll().where { UserTable.name eq "a" }.toList() }
    fun plainKeys() = transaction { (Visits innerJoin UserTable).select(Visits.id).toList() }
    fun plainKeysBack() = transaction { UserTable.leftJoin(Visits).select(UserTable.id).toList() }
    fun ownOperator() = transaction { Orders.select(Orders.id).where { (Orders.note matches "a") and (Orders.isOpen eq true) }.toList() }
    fun operatorOfConditions() = transaction { Orders.select(Orders.id).where { Matches(Orders.id eq 1, Orders.note) }.toList() }
    fun ownFunction() = transaction { ReviewsTable.select(Stars(ReviewsTable.stars)).toList() }
    fun classes() = transaction { Orders.select(Orders.id).where { AndOp(listOf(Orders.id eq 1, Orders.isOpen eq true)) }.toList() }
    fun wholeNames() = transaction { Orders.select(Orders.id).where { org.jetbrains.exposed.v1.core.OrOp(listOf(Orders.id eq 1, Orders.id eq 2)) }.toList() }

    fun forEachOfMap(names: List<String>) = transaction {
        names.associateWith { it.length }.forEach { (name, _) -> Customers.deleteWhere { Customers.name eq name } }
    }
    fun entries() = transaction {
        for ((name, amount) in mapOf("a" to 1)) Stock.update({ Stock.sku eq name }) { it[Stock.amount] = amount }
    }
    fun computeIfAbsent(names: List<String>) = transaction {
        val known = HashMap<String, Int>()
        names.forEach { name -> known.computeIfAbsent(name) { Customers.insertAndGetId { it[Customers.name] = name }.value } }
    }
    fun getOrPut(names: List<String>) = transaction {
        val known = mutableMapOf<String, List<ResultRow>>()
        for (name in names) known.getOrPut(name) { Customers.select(Customers.id).where { Customers.name eq name }.toList() }
    }
    fun scoped(id: Int?) = transaction {
        id?.let { Orders.deleteWhere { Orders.id eq it } }
        id.run { Tags.deleteAll() }
    }
    fun also(id: Int) = transaction { Orders.select(Orders.note).where { Orders.id eq id }.also { it.count() }.toList() }
    fun applied(id: Int?) = transaction {
        Orders.select(Orders.id).apply { if (id != null) where { Orders.id eq id } else limit(3) }.toList()
    }
    fun caught(id: Int) = transaction {
        try { Orders.deleteWhere { Orders.id eq id } } catch (e: IllegalStateException) { 0 } finally { ReviewsTable.select(ReviewsTable.id).toList() }
    }
    fun runCatching(id: Int) = transaction { runCatching { Orders.deleteWhere { Orders.id eq id } }.getOrDefault(0) }
    fun ifEmpty(name: String) = transaction {
        Customers.select(Customers.id).where { Customers.name eq name }.toList().ifEmpty { Customers.select(Customers.id).toList() }
    }
    fun elvis(name: String) = transaction {
        Customers.select(Customers.id).where { Customers.name eq name }.firstOrNull() ?: Customers.insert { it[Customers.name] = name }
    }

    fun queryFromLoop(names: List<String>) = transaction {
        var query: Query? = null
        for (name in names) {
            query = Customers.select(Customers.id).where { Customers.name eq name }
        }
        query?.toList()
    }
    fun conditionFromLoop(names: List<String>) = transaction {
        var condition: Op<Boolean>? = null
        for (name in names) {
            val own = Customers.name eq name
            condition = condition?.or(own) ?: own
        }
        condition?.let { Customers.select(Customers.id).where(it).toList() }
    }
    fun twiceInRound(names: List<String>) = transaction {
        var condition: Op<Boolean> = Customers.city eq "a"
        for (name in names) {
            condition = condition or (Customers.name eq name)
            condition = condition or (Customers.email eq name)
        }
        Customers.select(Customers.id).where { condition }.toList()
    }
    fun differentRounds(names: List<String>) = transaction {
        val query = Customers.select(Customers.id)
        for (name in names) {
            if (name == "a") query.orWhere { Customers.name eq name } else query.orWhere { Customers.email eq name }
        }
        query.toList()
    }
    fun listOfConditions(names: List<String>, city: String?) = transaction {
        val all = mutableListOf<Op<Boolean>>()
        if (city != null) all += Customers.city eq city
        names.forEach { all.add(Customers.name neq it) }
        if (all.isEmpty()) Customers.select(Customers.id).toList() else Customers.select(Customers.id).where(all.compoundAnd()).toList()
    }
    fun compoundEmpty(city: String?) = transaction {
        val all = listOfNotNull(city?.let { Customers.city eq it })
        Customers.select(Customers.id).where { all.compoundAnd() }.toList()
    }
    fun changedInRounds() = transaction {
        var page = 0L
        do {
            val rows = Orders.select(Orders.id).orderBy(Orders.id).limit(1).offset(page).toList()
            page++
        } while (rows.size == 1 && page < 3)
    }
    fun helperTwice(a: Int, b: Int) = transaction {
        val first = open(a)
        val second = open(b)
        if (first != null && second == null) Tags.deleteAll()
    }
    private fun open(id: Int) = Orders.select(Orders.id).where { (Orders.id eq id) and (Orders.isOpen eq true) }.firstOrNull()
    fun nothingToSet(note: String?) = transaction { Orders.update({ Orders.id eq 1 }) { if (note != null) it[Orders.note] = note } }
    fun early(names: List<String>) = transaction {
        if (names.isEmpty()) return@transaction 0
        Customers.deleteWhere { Customers.name inList names }
    }
    fun functionFromOutside(id: Int) = listed { Orders.id eq id }
    private fun listed(filter: () -> Op<Boolean>) = transaction { Orders.select(Orders.id).where { filter() }.toList() }
    fun conditionAsArgument(id: Int) = listedBy(Orders.id eq id)
    private fun listedBy(filter: Op<Boolean>) = transaction { Orders.select(Orders.id).where(filter).toList() }
    fun exists(id: Int) = transaction { !Orders.select(Orders.id).where { Orders.id eq id }.empty() }
    fun explained(id: Int) = transaction { explain { Orders.select(Orders.id).where { Orders.id eq id } }.toList() }
    fun fails(name: String?) = transaction {
        val own = name?.trim() ?: error("no name")
        Customers.insert { it[Customers.name] = own }
    }
}
