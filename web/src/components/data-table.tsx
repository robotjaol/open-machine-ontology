import { useMemo, useState, type ReactNode } from "react";
import { Empty } from "@/components/ui/blocks";
import { Table, Td, Th } from "@/components/ui/table";

export type Column<T> = {
  key: string;
  label: string;
  render?: (row: T) => ReactNode;
  sortValue?: (row: T) => string | number | null;
  className?: string;
};

type Props<T> = {
  rows: T[];
  columns: Column<T>[];
  rowKey: (row: T) => string;
  empty: string;
  onRowClick?: (row: T) => void;
};

// click header to sort
export function DataTable<T>({ rows, columns, rowKey, empty, onRowClick }: Props<T>) {
  const [sortKey, setSortKey] = useState("");
  const [ascending, setAscending] = useState(true);

  const sorted = useMemo(() => {
    const column = columns.find((item) => item.key === sortKey);
    if (!column?.sortValue) return rows;
    const read = column.sortValue;
    const copy = [...rows];
    copy.sort((left, right) => {
      const a = read(left);
      const b = read(right);
      if (a === b) return 0;
      if (a === null) return 1;
      if (b === null) return -1;
      return (a < b ? -1 : 1) * (ascending ? 1 : -1);
    });
    return copy;
  }, [rows, columns, sortKey, ascending]);

  function toggle(column: Column<T>) {
    if (!column.sortValue) return;
    if (sortKey === column.key) setAscending(!ascending);
    else {
      setSortKey(column.key);
      setAscending(true);
    }
  }

  if (rows.length === 0) return <Empty title={empty} />;

  return (
    <Table>
      <thead>
        <tr>
          {columns.map((column) => (
            <Th
              key={column.key}
              aria-sort={sortKey === column.key ? (ascending ? "ascending" : "descending") : undefined}
              className={column.sortValue ? "cursor-pointer select-none" : ""}
              onClick={() => toggle(column)}
            >
              {column.label}
              {sortKey === column.key ? (ascending ? " ^" : " v") : ""}
            </Th>
          ))}
        </tr>
      </thead>
      <tbody>
        {sorted.map((row) => (
          <tr
            key={rowKey(row)}
            className={onRowClick ? "cursor-pointer hover:bg-surface" : ""}
            onClick={() => onRowClick?.(row)}
          >
            {columns.map((column) => (
              <Td key={column.key} className={column.className}>
                {column.render ? column.render(row) : String((row as Record<string, unknown>)[column.key] ?? "")}
              </Td>
            ))}
          </tr>
        ))}
      </tbody>
    </Table>
  );
}
