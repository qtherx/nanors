import { useEffect, useState } from "react";
import { login, logout, register } from "./api/authApi";
import { createItem, deleteItem, getAll, updateItem } from "./api/todoApi";
import { CreateToDoItem } from "./components/CreateToDoItem";
import { ToDoItemCard } from "./components/ToDoItemCard";
import type { ToDoItem } from "./interfaces/toDoItems";
import init, { rust_generate_button_text } from "../rust-interface/pkg/rust_interface";
import "./App.css";

function App() {
  const [token, setToken] = useState<string | null>(() => localStorage.getItem("token"));
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [isRegister, setIsRegister] = useState(false);

  const [items, setItems] = useState<ToDoItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [wasmReady, setWasmReady] = useState(false);
  const [rustGenerateButtonText, setRustGenerateButtonText] = useState<
    ((input: string) => string) | null
  >(null);

  useEffect(() => {
    init()
      .then(() => {
        setRustGenerateButtonText(() => rust_generate_button_text);
        setWasmReady(true);
      })
      .catch((err: unknown) => console.error("Error initializing WASM: ", err));
  }, []);

  useEffect(() => {
    if (!wasmReady || !token) return;
    setLoading(true);
    getAll()
      .then(setItems)
      .catch((err: Error) => setError(err.message))
      .finally(() => setLoading(false));
  }, [wasmReady, token]);

  async function handleAuth(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    try {
      const nextToken = isRegister
        ? await register(email, password)
        : await login(email, password);
      setToken(nextToken);
    } catch (err) {
      setError((err as Error).message);
    }
  }

  async function handleLogout() {
    await logout();
    setToken(null);
    setItems([]);
  }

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

  if (!token) {
    return (
      <main className="app-container">
        <h1>nanors To-Do</h1>
        <form onSubmit={handleAuth} className="create-form">
          <input
            type="email"
            placeholder="Email"
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            required
          />
          <input
            type="password"
            placeholder="Password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            required
          />
          <button type="submit">{isRegister ? "Register" : "Login"}</button>
        </form>
        <button
          type="button"
          className="btn-toggle"
          onClick={() => setIsRegister((prev) => !prev)}
        >
          {isRegister ? "Already have an account? Login" : "Need an account? Register"}
        </button>
        {error && <p className="error-banner">{error}</p>}
      </main>
    );
  }

  return (
    <main className="app-container">
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
        <h1>nanors To-Do</h1>
        <button className="btn-delete" onClick={handleLogout}>
          Logout
        </button>
      </div>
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
              buttonText={
                rustGenerateButtonText
                  ? rustGenerateButtonText(item.status)
                  : undefined
              }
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
