package shop

import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import java.lang.reflect.ParameterizedType
import java.lang.reflect.Type
import java.util.TreeSet
import java.util.UUID
import kotlin.reflect.jvm.kotlinFunction
import org.jetbrains.exposed.v1.dao.exceptions.EntityNotFoundException
import org.jetbrains.exposed.v1.exceptions.UnsupportedByDialectException
import org.jetbrains.exposed.v1.jdbc.Database

/** Calls every function with every combination of arguments, and prints the SQL that Exposed sends. */
fun main(args: Array<String>) {
    val driver = Driver(args[0])
    Database.connect(driver::connection)
    for (target in listOf(Selects(), Joins(), Unions(), Conditions(), Search(), Fields(), Writes(), NamesOf(), Flows(), Shapes(), Entities())) {
        val methods = target.javaClass.declaredMethods.sortedBy { it.name }
        methods.filter { Modifier.isPublic(it.modifiers) && !it.isSynthetic && '$' !in it.name }.forEach { call(driver, target, it) }
    }
}

private fun call(driver: Driver, target: Any, method: Method) {
    val all = TreeSet<String>()
    val name = "${target.javaClass.simpleName}.${method.name}"
    // None, one, or two, or one for the first query and none for those after it.
    for (rows in listOf(listOf(0), listOf(1), listOf(2), listOf(1, 0))) {
        for (arguments in combinations(method)) {
            driver.start(rows)
            try {
                method.invoke(target, *arguments.toTypedArray())
            } catch (e: InvocationTargetException) {
                // This database does not have it.
                if (e.cause is UnsupportedByDialectException) return System.err.println("$name: ${e.cause!!.message}")
                // `single()` wants one row, and an object has to be there if another one refers to it.
                val why = e.cause!!.message.orEmpty()
                val isCount = e.cause is NoSuchElementException || "more than one element" in why || why in ERRORS || why.startsWith("Cannot find")
                val isGone = e.cause is EntityNotFoundException
                if (!isCount && !isGone) throw IllegalStateException(name, e.cause)
            }
            all += driver.sent
        }
    }
    println("-- $name")
    all.forEach(::println)
}

/** What the code or Exposed says if it sends nothing. */
private val ERRORS = listOf(
    "no name",
    "Empty collection can't be reduced.",
    "Can't prepare UPDATE statement without fields to update",
)

private fun combinations(method: Method): List<List<Any?>> {
    val nullable = method.kotlinFunction!!.parameters.drop(1).map { it.type.isMarkedNullable }
    return method.genericParameterTypes.foldIndexed(listOf(listOf())) { i, all, type ->
        val values = values(type) + if (nullable[i]) listOf(null) else listOf()
        all.flatMap { start -> values.map { start + it } }
    }
}

private fun values(type: Type): List<Any?> {
    if (type is ParameterizedType && type.rawType == List::class.java) {
        val of = type.actualTypeArguments[0]
        val two = if (of == String::class.java) listOf("a", "b") else listOf(1, 2)
        return listOf(two.take(1), two, listOf())
    }
    return when (type) {
        Int::class.java, Int::class.javaObjectType -> listOf(1)
        String::class.java -> listOf("a", "b", "c")
        Status::class.java -> listOf(Status.PAID)
        UUID::class.java -> listOf(UUID(0, 1))
        Line::class.java -> listOf(Line("a", 1), Line("a", null))
        Boolean::class.java -> listOf(true, false)
        else -> error("no values for $type")
    }
}
