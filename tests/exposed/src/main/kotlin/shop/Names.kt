package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.dao.id.CompositeID
import org.jetbrains.exposed.v1.core.dao.id.EntityID
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

/** Which names have quotes. */
class NamesOf {
    fun all() = transaction { Names.selectAll().toList() }
    fun insert() = transaction { Names.insert { it[order] = 1; it[userName] = "a"; it[upper] = 1; it[comment] = "a"; it[version] = 1; it[limit] = 1; it[dashed] = 1 } }
    fun update() = transaction { Names.update({ Names.userName eq "a" }) { it[upper] = 2; it[limit] = 3 } }
    fun aliased() = transaction { val n = Names.alias("NamesTable"); n.select(n[Names.userName]).toList() }
    fun aliasedKeyword() = transaction { val n = Names.alias("table"); n.select(n[Names.order]).toList() }
    fun aliasedField() = transaction { Names.select(Names.order.alias("userId")).toList() }
    fun reserved() = transaction { Reserved.selectAll().where { Reserved.group eq "a" }.toList() }
    fun reservedInsert() = transaction { Reserved.insert { it[group] = "a" }[Reserved.id] }
    fun reservedDelete() = transaction { Reserved.deleteWhere { group eq "a" } }
    fun mixedCase() = transaction { MixedCase.selectAll().where { MixedCase.labelText eq "a" }.toList() }
    fun mixedCaseUpdate() = transaction { MixedCase.update({ MixedCase.id eq 1 }) { it[labelText] = "a" } }
    fun byObject() = transaction { ReviewsTable.selectAll().where { ReviewsTable.id eq 1L }.toList() }
    fun byObjectInsert() = transaction { ReviewsTable.insertAndGetId { it[text] = "a"; it[stars] = 5 }.value }
    fun textId(iso: String) = transaction { Countries.selectAll().where { Countries.id eq iso }.toList() }
    fun textIdInsert(iso: String) = transaction { Countries.insert { it[id] = iso; it[title] = "a" } }
    fun twoIds() = transaction { Shelves.selectAll().where { Shelves.hall eq 1 }.toList() }
    fun compositeId() = transaction { Shelves.selectAll().where { Shelves.id eq CompositeID { it[Shelves.hall] = 1; it[Shelves.place] = 2 } }.toList() }
    fun ofEntityId() = transaction { Orders.select(Orders.id).where { Orders.buyer eq EntityID(1, Customers) }.toList() }
}
