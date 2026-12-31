package shop

import java.lang.reflect.Method
import java.lang.reflect.Modifier
import java.util.TreeSet
import org.jetbrains.exposed.sql.Database

/** Calls every function, and prints the SQL that Exposed sends. */
fun main(args: Array<String>) {
    val driver = Driver(args[0])
    Database.connect(driver::connection)
    for (target in listOf(Old(), Reads())) {
        val methods = target.javaClass.declaredMethods.filter { Modifier.isPublic(it.modifiers) && '$' !in it.name }
        methods.sortedBy { it.name }.forEach { call(driver, target, it) }
    }
}

private fun call(driver: Driver, target: Any, method: Method) {
    val all = TreeSet<String>()
    val arguments = when (method.parameterTypes.firstOrNull()) {
        null -> listOf(listOf())
        String::class.java -> listOf(listOf("a"), listOf(null))
        else -> listOf(listOf(listOf<String>()), listOf(listOf("a")), listOf(listOf("a", "b")))
    }
    for (one in arguments) {
        driver.start(listOf(1))
        method.invoke(target, *one.toTypedArray())
        all += driver.sent
    }
    println("-- ${target.javaClass.simpleName}.${method.name}")
    all.forEach(::println)
}
