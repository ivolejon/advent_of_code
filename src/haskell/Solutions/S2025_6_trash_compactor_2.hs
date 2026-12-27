module Solutions.S2025_6_trash_compactor_2 where

import Data.Char (isDigit)
import Data.List (foldl')

isTrimChar :: Char -> Bool
isTrimChar c = c == ' ' || c == 'u' || c == '*' || c == '+'

trim :: String -> String
trim = reverse . dropWhile isTrimChar . reverse . dropWhile isTrimChar

parseNum :: String -> Maybe Integer
parseNum s =
  let t = trim s
  in case t of
       [] -> Nothing
       ('-':ds) | not (null ds) && all isDigit ds -> Just (negate (read ds))
       _ | all isDigit t && not (null t) -> Just (read t)
       _ -> Nothing

headOrSpace :: String -> Char
headOrSpace [] = ' '
headOrSpace (c:_) = c

dropOne :: String -> String
dropOne [] = []
dropOne (_:xs) = xs

step :: ([[Char]], [Integer], Integer) -> Int -> ([[Char]], [Integer], Integer)
step (rows, cur, total) _ =
  let col = map headOrSpace rows
      op = foldl' (\o c -> if c == '*' || c == '+' then c else o) 'u' col
      rows' = map dropOne rows
      cur' = case parseNum col of
               Just n -> n : cur
               Nothing -> cur
  in if op == '*' || op == '+'
       then let start = if op == '*' then 1 else 0
                s = foldl' (\a b -> if op == '*' then a * b else a + b) start cur'
            in (rows', [], total + s)
       else (rows', cur', total)

solution :: IO ()
solution = do
  content <- readFile "src/data/2025_6_trash_compactor.txt"
  let ls = filter (not . null) (lines content)
  if null ls
    then putStrLn "Final sum: 0"
    else do
      let lineLength = length (head ls)
          padded = map (\l -> take lineLength (l ++ repeat ' ')) ls
          reversedRows = map reverse padded
          (_, _, finalSum) = foldl' step (reversedRows, [], 0) [1 .. lineLength]
      putStrLn ("Final sum: " ++ show finalSum)
