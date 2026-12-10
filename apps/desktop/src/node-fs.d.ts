// Declaración mínima para los tests que leen archivos del repo
// (contract-parity.test.ts). El proyecto no depende de @types/node:
// la app corre en el navegador y solo los tests de vitest tocan disco.
declare module "node:fs" {
  export function readFileSync(path: URL, encoding: "utf8"): string;
}
