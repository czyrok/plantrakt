type UnionToIntersection<U> = (U extends any ? (k: U) => void : never) extends (
  k: infer I,
) => void
  ? I
  : never;

type LastOf<T> =
  UnionToIntersection<T extends any ? () => T : never> extends () => infer R
    ? R
    : never;

// TS4.0+
type Push<T extends any[], V> = [...T, V];

// https://stackoverflow.com/questions/52855145/typescript-object-type-to-array-type-tuple
// TS4.1+
type TuplifyUnion<
  T,
  L = LastOf<T>,
  N = [T] extends [never] ? true : false,
> = true extends N ? [] : Push<TuplifyUnion<Exclude<T, L>>, L>;

export type RecordValuesTuple<
  T,
  KS extends any[] = TuplifyUnion<keyof T>,
  R extends any[] = [],
> = KS extends [infer K, ...infer KT]
  ? RecordValuesTuple<T, KT, [...R, T[K & keyof T]]>
  : R;
