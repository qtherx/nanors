export type TaskStatus = "PENDING" | "DONE";

export interface ToDoItem {
  title: string;
  status: TaskStatus;
}
