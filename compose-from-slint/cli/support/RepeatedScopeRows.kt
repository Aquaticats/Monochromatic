package screensonce.runtime

// What: `class SlintRepeatedRows<T>` keeps one row state object at each place of a `for` element.
// Why: the layout's pure size functions and the composable tree read the same row states, an existing row keeps
// its state when the model changes, and a model that grows makes only the new rows.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintRepeatedRows<T> {
//   private rows: T[] = [];
//   private items: unknown[] = [];
//   syncList<I>(model: I[], create: (item: I, index: number) => T, update: (row: T, item: I, index: number) => void): T[] { ... }
//   syncCount(count: number, create: (item: number, index: number) => T, update: (row: T, item: number, index: number) => void): T[] { ... }
//   instances(): T[] { return this.rows; }
// }
// ```
class SlintRepeatedRows<T> {
    // What: `rows` holds the state object of each row place in model order.
    // Why: the composable tree and the pure size functions both read these same objects.
    private val rows = ArrayList<T>()

    // What: `items` holds the model item last applied at each place.
    // Why: an unchanged item needs no property write, so a changed sibling row does not recompose this one.
    private val items = ArrayList<Any?>()

    // What: `boxCells` holds one cached layout cell for each row place.
    // Why: a layout size read on every frame must not allocate a cell object for every row again.
    private val boxCells = ArrayList<SlintBoxCell>()

    // What: `fun syncList(model, create, update)` aligns the rows with a list model and returns them.
    // Why: a layout size read and a composable pass both call this before they use the row states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // syncList<I>(model: I[], create, update): T[] { ... }
    // ```
    fun <I> syncList(
        model: List<I>,
        create: (I, Int) -> T,
        update: (T, I, Int) -> Unit,
    ): List<T> {
        // Drop places beyond the new model size.
        while (rows.size > model.size) {
            rows.removeAt(rows.size - 1)
            items.removeAt(items.size - 1)
        }
        // Add a state object for each new place and update existing places whose item changed.
        for (index in 0 until model.size) {
            val item = model[index]
            if (index < rows.size) {
                if (items[index] != item) {
                    items[index] = item
                    update(rows[index], item, index)
                }
            } else {
                val created = create(item, index)
                rows.add(created)
                items.add(item)
                update(created, item, index)
            }
        }
        return rows
    }

    // What: `fun syncCount(count, create, update)` aligns the rows with a counted model and returns them.
    // Why: a numeric `for` model repeats rows with their index as item and never builds a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // syncCount(count: number, create, update): T[] { ... }
    // ```
    fun syncCount(
        count: Int,
        create: (Int, Int) -> T,
        update: (T, Int, Int) -> Unit,
    ): List<T> {
        // Negative or zero counts have no rows.
        val clamped = maxOf(0, count)
        // Drop places beyond the new count.
        while (rows.size > clamped) {
            rows.removeAt(rows.size - 1)
            items.removeAt(items.size - 1)
        }
        // Add a state object for each new index.
        while (rows.size < clamped) {
            val index = rows.size
            items.add(index)
            val created = create(index, index)
            rows.add(created)
            update(created, index, index)
        }
        return rows
    }

    // Read the row state objects in model order.
    fun instances(): List<T> = rows

    // What: `fun cells(create, update)` returns one reusable layout cell per row in model order.
    // Why: a scope holding a thousand rows must not build a thousand cell objects each time its size is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cells(create: (row: T) => SlintBoxCell, update: (cell: SlintBoxCell, row: T) => void): SlintBoxCell[] { ... }
    // ```
    fun cells(
        create: (T) -> SlintBoxCell,
        update: (SlintBoxCell, T) -> Unit,
    ): List<SlintBoxCell> {
        // Drop cells whose row places left the model.
        while (boxCells.size > rows.size) {
            boxCells.removeAt(boxCells.size - 1)
        }
        // Add one cell for each new row place.
        while (boxCells.size < rows.size) {
            boxCells.add(create(rows[boxCells.size]))
        }
        // Refresh every cell's constraints from its live row state.
        for (index in rows.indices) {
            update(boxCells[index], rows[index])
        }
        return boxCells
    }
}
