import { useCallback, useEffect, useRef, useState } from "react";

// repeat a loader
export function usePoll<T>(loader: () => Promise<T>, ms: number) {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState("");
  const run = useRef<() => Promise<void>>(async () => undefined);

  useEffect(() => {
    let active = true;
    run.current = async () => {
      try {
        const value = await loader();
        if (active) {
          setData(value);
          setError("");
        }
      } catch (problem) {
        if (active) setError(problem instanceof Error ? problem.message : String(problem));
      }
    };
    run.current();
    const timer = setInterval(() => run.current(), ms);
    return () => {
      active = false;
      clearInterval(timer);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ms]);

  // fetch now
  const reload = useCallback(() => run.current(), []);
  return { data, error, reload };
}
