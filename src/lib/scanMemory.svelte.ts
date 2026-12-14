// Ce dont l'écran « Numériser » se souvient d'un vêtement à l'autre, tant que
// l'application reste ouverte : la dernière catégorie et les dernières saisons
// choisies. Pratique pour numériser une pile de pulls d'hiver à la suite.

export const scanMemory = $state({ category: "", seasons: [] as string[] });
