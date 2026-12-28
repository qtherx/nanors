import type { ToDoItem } from "../interfaces/toDoItems";

interface ToDoItemCardProps {
  item: ToDoItem;
  buttonText?: string;
  onToggle: (item: ToDoItem) => Promise<void>;
  onDelete: (title: string) => Promise<void>;
}

export function ToDoItemCard({
  item,
  buttonText,
  onToggle,
  onDelete,
}: ToDoItemCardProps) {
  const isDone = item.status === "DONE";

  return (
    <div className={`todo-card ${isDone ? "todo-done" : ""}`}>
      <div className="todo-info">
        <span className="todo-title">{item.title}</span>
        <span className={`todo-badge ${isDone ? "badge-done" : "badge-pending"}`}>
          {item.status}
        </span>
      </div>
      <div className="todo-actions">
        <button className="btn-toggle" onClick={() => onToggle(item)}>
          {buttonText ?? (isDone ? "Mark Pending" : "Mark Done")}
        </button>
        <button className="btn-delete" onClick={() => onDelete(item.title)}>
          Delete
        </button>
      </div>
    </div>
  );
}
