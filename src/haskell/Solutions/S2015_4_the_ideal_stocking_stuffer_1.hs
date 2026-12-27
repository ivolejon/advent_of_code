{-# LANGUAGE BangPatterns #-}
module Solutions.S2015_4_the_ideal_stocking_stuffer_1 (solution) where

import Data.Bits
import Data.List (foldl')
import Data.Word
import qualified Data.ByteString as BS
import qualified Data.ByteString.Char8 as BC

solution :: IO ()
solution = go 0
  where
    go :: Word32 -> IO ()
    go counter = do
      putStrLn ("Trying number: " ++ show counter)
      let msg = BC.pack ("ckczppom" ++ show counter)
          digest = md5 msg
      if BS.index digest 0 == 0
           && BS.index digest 1 == 0
           && (BS.index digest 2 .&. 0xF0) == 0
        then putStrLn ("Found number: " ++ show counter)
        else go (counter + 1)

md5 :: BS.ByteString -> BS.ByteString
md5 msg =
  let msgBytes = BS.unpack msg
      len = length msgBytes
      bitLen = fromIntegral len * 8 :: Word64
      padLen = (56 - ((len + 1) `mod` 64)) `mod` 64
      padded = msgBytes ++ [0x80] ++ replicate padLen 0 ++ word64Le bitLen
      blocks = chunksOf 64 padded
      (a, b, c, d) = foldl' processBlock (0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476) blocks
  in BS.pack (word32Le a ++ word32Le b ++ word32Le c ++ word32Le d)

chunksOf :: Int -> [a] -> [[a]]
chunksOf _ [] = []
chunksOf n xs =
  let (h, t) = splitAt n xs
  in h : chunksOf n t

word32Le :: Word32 -> [Word8]
word32Le x = [fromIntegral ((x `shiftR` (8 * i)) .&. 0xff) | i <- [0 .. 3]]

word64Le :: Word64 -> [Word8]
word64Le x = [fromIntegral ((x `shiftR` (8 * i)) .&. 0xff) | i <- [0 .. 7]]

decodeWords :: [Word8] -> [Word32]
decodeWords [] = []
decodeWords (a:b:c:d:rest) =
  (fromIntegral a
   .|. (fromIntegral b `shiftL` 8)
   .|. (fromIntegral c `shiftL` 16)
   .|. (fromIntegral d `shiftL` 24)) : decodeWords rest
decodeWords _ = []

processBlock :: (Word32, Word32, Word32, Word32) -> [Word8] -> (Word32, Word32, Word32, Word32)
processBlock (a0, b0, c0, d0) block =
  let m = decodeWords block
      step (!a, !b, !c, !d) i =
        let (f, g) =
              if i < 16
                then ((b .&. c) .|. (complement b .&. d), i)
                else if i < 32
                  then ((d .&. b) .|. (complement d .&. c), (5 * i + 1) `mod` 16)
                  else if i < 48
                    then (b `xor` c `xor` d, (3 * i + 5) `mod` 16)
                    else (c `xor` (b .|. complement d), (7 * i) `mod` 16)
            rotated = rotateL (a + f + (md5K !! i) + (m !! g)) (md5S !! i)
        in (d, b + rotated, b, c)
      (a, b, c, d) = foldl' step (a0, b0, c0, d0) [0 .. 63]
  in (a0 + a, b0 + b, c0 + c, d0 + d)

md5K :: [Word32]
md5K =
  [ 0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee
  , 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501
  , 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be
  , 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821
  , 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa
  , 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8
  , 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed
  , 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a
  , 0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c
  , 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70
  , 0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05
  , 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665
  , 0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039
  , 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1
  , 0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1
  , 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391
  ]

md5S :: [Int]
md5S =
  [ 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22
  , 5,  9, 14, 20, 5,  9, 14, 20, 5,  9, 14, 20, 5,  9, 14, 20
  , 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23
  , 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21
  ]
