module Solutions.S2025_5_cafeteria_1 where

import Data.List (nub)

parseRange :: String -> (Integer, Integer)
parseRange s =
  case break (== '-') s of
    (a, '-':b) -> (read a, read b)
    _ -> (0, 0)

solution :: IO ()
solution = do
  content <- readFile "src/data/2025_5_cafeteria.txt"
  let ls = filter (not . null) (lines content)
      (rangeLines, valueLines) = span (elem '-') ls
      ranges = map parseRange rangeLines
      values = map read valueLines :: [Integer]
      isFresh v = any (\(a, b) -> v >= a && v <= b) ranges
      fresh = nub (filter isFresh values)
  putStrLn ("Is fresh count: " ++ show (length fresh))
