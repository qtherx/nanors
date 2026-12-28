import { useEffect, useState } from "react";
import { createItem, deleteItem, getAll, updateItem } from "./api/todoApi";
import { CreateToDoItem } from "./components/CreateToDoItem";
import { ToDoItemCard } from "./components/ToDoItemCard";
import type { ToDoItem } from "./interfaces/toDoItems";
import "./App.css";

function App() {
  const [items, setItems] = useState<ToDoItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getAll()
      .then(setItems)
      .catch((err: Error) => setError(err.message))
      .finally(() => setLoading(false));
  }, []);

  async function handleCreate(title: string) {
    setError(null);
    try {
      const updated = await createItem(title);
      setItems(updated);
    } catch (err) {
      setError((err as Error).message);
    }
  }

  async function handleToggle(item: ToDoItem) {
    setError(null);
    const nextStatus = item.status === "DONE" ? "PENDING" : "DONE";
    try {
      const updated = await updateItem({ ...item, status: nextStatus });
      setItems(updated);
    } catch (err) {
      setError((err as Error).message);
    }
  }

  async function handleDelete(title: string) {
    setError(null);
    try {
      const updated = await deleteItem(title);
      setItems(updated);
    } catch (err) {
      setError((err as Error).message);
    }
  }

  return (
    <main className="app-container">
      <h1>nanors To-Do</h1>
      <CreateToDoItem onCreate={handleCreate} />

      {error && <p className="error-banner">{error}</p>}

      {loading ? (
        <p className="status-text">Loading tasks...</p>
      ) : items.length === 0 ? (
        <p className="status-text">No tasks yet. Add one above!</p>
      ) : (
        <section className="todo-list">
          {items.map((item) => (
            <ToDoItemCard
              key={item.title}
              item={item}
              onToggle={handleToggle}
              onDelete={handleDelete}
            />
          ))}
        </section>
      )}
    </main>
  );
}

export default App;
