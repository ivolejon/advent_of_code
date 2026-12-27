module Solutions.S2025_5_cafeteria_2 where

import Data.List (sortBy)
import Data.Ord (comparing)

parseRange :: String -> (Integer, Integer)
parseRange s =
  case break (== '-') s of
    (a, '-':b) -> (read a, read b)
    _ -> (0, 0)

addRange :: [(Integer, Integer)] -> (Integer, Integer) -> [(Integer, Integer)]
addRange [] r = [r]
addRange ((a, b):rest) (c, d)
  | c <= b = (a, max b d) : rest
  | otherwise = (c, d) : (a, b) : rest

solution :: IO ()
solution = do
  content <- readFile "src/data/2025_5_cafeteria.txt"
  let ls = filter (not . null) (lines content)
      (rangeLines, _) = span (elem '-') ls
      ranges = sortBy (comparing fst) (map parseRange rangeLines)
      merged = foldl addRange [] ranges
      total = sum [b - a + 1 | (a, b) <- merged]
  putStrLn ("Is fresh count: " ++ show total)
