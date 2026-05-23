import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

/**
 * shadcn standard className helper.
 * fulfills: G-STR-COMP-001
 */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
