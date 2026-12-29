import type { ToDoItem } from "../interfaces/toDoItems";

const API_BASE = import.meta.env.VITE_API_BASE ?? "http://127.0.0.1:8080/v1/item";

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const token = localStorage.getItem("token");
  const res = await fetch(`${API_BASE}${path}`, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
      ...init?.headers,
    },
  });

  if (!res.ok) {
    const text = await res.text();
    throw new Error(text || `Request failed with status ${res.status}`);
  }

  return res.json() as Promise<T>;
}

export function getAll(): Promise<ToDoItem[]> {
  return request<ToDoItem[]>("/get");
}

export function createItem(title: string): Promise<ToDoItem[]> {
  return request<ToDoItem[]>("/create", {
    method: "POST",
    body: JSON.stringify({ title, status: "PENDING" }),
  });
}

export function updateItem(item: ToDoItem): Promise<ToDoItem[]> {
  return request<ToDoItem[]>("/update", {
    method: "PATCH",
    body: JSON.stringify(item),
  });
}

export function deleteItem(title: string): Promise<ToDoItem[]> {
  return request<ToDoItem[]>(`/delete/${encodeURIComponent(title)}`, {
    method: "DELETE",
  });
}
