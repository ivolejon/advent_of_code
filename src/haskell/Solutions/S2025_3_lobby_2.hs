module Solutions.S2025_3_lobby_2 where

import Data.Char (digitToInt)

findMaxSubsequence :: String -> Int -> String
findMaxSubsequence bank targetLen = go 0 []
  where
    totalLen = length bank

    go currentIndex result
      | length result >= targetLen = result
      | otherwise =
          let needed = targetLen - length result
              maxSearchIndex = totalLen - needed
              (bestDigit, bestIndex) =
                search currentIndex maxSearchIndex '\0' currentIndex
          in go (bestIndex + 1) (result ++ [bestDigit])

    search searchIndex maxSearchIndex bestDigit bestIndex
      | searchIndex > maxSearchIndex = (bestDigit, bestIndex)
      | digit > bestDigit =
          if digit == '9'
            then (digit, searchIndex)
            else search (searchIndex + 1) maxSearchIndex digit searchIndex
      | otherwise =
          search (searchIndex + 1) maxSearchIndex bestDigit bestIndex
      where
        digit = bank !! searchIndex

parseDigits :: String -> Integer
parseDigits = foldl step 0
  where
    step acc ch = acc * 10 + toInteger (digitToInt ch)

solveRow :: String -> IO Integer
solveRow row = do
  let targetLen = 12
      toRemove = length row - targetLen
  putStrLn ("To remove: " ++ show toRemove)
  let result = findMaxSubsequence row targetLen
  return (parseDigits result)

solution :: IO ()
solution = do
  content <- readFile "src/data/2025_3_lobby.txt"
  let rows = lines content
  values <- mapM solveRow rows
  putStrLn ("Sum: " ++ show (sum values))
